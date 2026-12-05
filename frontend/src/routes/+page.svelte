<script lang="ts">
	import { SvelteSet } from 'svelte/reactivity';
	import {
		api,
		type ScanResults as ScanResultsType,
		type AppState,
		type ToolConfig,
		type ScanProgress,
		type ActionNotice,
	} from '$lib/api';
	import DirectoryBrowserModal from '$lib/components/DirectoryBrowserModal.svelte';
	import ToolSidebar from '$lib/components/ToolSidebar.svelte';
	import ScanConfig from '$lib/components/ScanConfig.svelte';
	import ScanResults from '$lib/components/ScanResults.svelte';
	import FilePreview from '$lib/components/FilePreview.svelte';
	import Settings from '$lib/components/Settings.svelte';
	import { loadUiState, saveUiState, type UiState } from '$lib/stores/uiState';
	import { onDestroy } from 'svelte';
	import { DEFAULT_TOOL_CONFIGS } from '$lib/defaults';

	// ---- State ----
	// Plain cache of the saved state of every tool, the template never reads it
	let backendState: AppState | null = null;
	let stateLoaded = $state(false);

	let includedDirs = $state<string[]>([]);
	let excludedDirs = $state<string[]>([]);
	let defaultExcludedDirs = $state<string[]>([]);
	let defaultExcludedItems = $state<string>('');
	let excludedItems = $state<string>('');

	let uiState = $state<UiState>(loadUiState());
	let activeTool = $state(uiState.activeTool);
	let selectedFile = $state<string | null>(uiState.selectedFile);
	let sidebarCollapsed = $state(uiState.sidebarCollapsed);
	let showSettings = $state(uiState.showSettings ?? false);
	let hideHardLinks = $state(uiState.hideHardLinks ?? true);

	let scanState = $state<'idle' | 'running' | 'cancelling' | 'completed' | 'error'>('idle');
	let scanError = $state('');
	let scanResults = $state.raw<ScanResultsType | null>(null);
	let scanProgress = $state<ScanProgress | null>(null);
	let scanId = $state('');
	const checkedFiles = new SvelteSet<string>();
	let selectedFileSize = $state(0);
	// Transient feedback for delete/fix/link actions, shown over the results view.
	let actionNotices = $state<Record<string, ActionNotice | null>>({});
	let actionNotice = $derived(actionNotices[activeTool] ?? null);

	let toolConfigs = $state<Record<string, ToolConfig>>(structuredClone(DEFAULT_TOOL_CONFIGS));

	let toolSelections = $state<Record<string, { path: string | null; size: number }>>({});
	let modalOpen = $state(false);
	let modalTarget: 'include' | 'exclude' = $state('include');

	let selectedFileGroup = $derived(
		selectedFile && scanResults
			? (scanResults.groups.find((g) => g.files.some((f) => f.path === selectedFile)) ?? null)
			: null,
	);

	let pollTimer: ReturnType<typeof setTimeout>;
	let pollGeneration = 0;
	let dirsTimeout: ReturnType<typeof setTimeout>;
	let checkedTimeout: ReturnType<typeof setTimeout>;
	let pendingCheckedSave: (() => void) | null = null;

	const SINGLE_FILE_TOOLS = new Set([
		'empty-folders',
		'big-files',
		'empty-files',
		'temporary',
		'invalid-symlinks',
		'broken-files',
		'bad-extensions',
		'exif-remover',
		'bad-names',
	]);

	// ---- Effects ----
	$effect(() => {
		loadState();
	});
	$effect(() => {
		saveUiState({ activeTool, selectedFile, sidebarCollapsed, hideHardLinks, showSettings });
	});
	$effect(() => {
		if (!stateLoaded) return;
		const included = [...includedDirs];
		const excluded = [...excludedDirs];
		const items = excludedItems;
		clearTimeout(dirsTimeout);
		dirsTimeout = setTimeout(() => {
			api.updateDirectories(included, excluded, items).catch(console.error);
		}, 500);
		return () => clearTimeout(dirsTimeout);
	});
	$effect(() => {
		if (!stateLoaded) return;
		const toolId = activeTool;
		const files = Array.from(checkedFiles);
		pendingCheckedSave = () => api.updateToolState(toolId, files).catch(console.error);
		clearTimeout(checkedTimeout);
		checkedTimeout = setTimeout(flushCheckedSave, 500);
	});

	function flushCheckedSave() {
		clearTimeout(checkedTimeout);
		pendingCheckedSave?.();
		pendingCheckedSave = null;
	}

	onDestroy(() => {
		stopPolling();
		clearTimeout(dirsTimeout);
		clearTimeout(checkedTimeout);
	});

	// ---- Helpers ----
	function fileSizeFor(path: string): number {
		if (!scanResults) return 0;
		for (const group of scanResults.groups) {
			for (const file of group.files) {
				if (file.path === path) return file.size ?? group.size;
			}
		}
		return 0;
	}

	function resultPaths(results: ScanResultsType | null | undefined): Set<string> {
		return new Set(results?.groups.flatMap((g) => g.files.map((f) => f.path)));
	}

	function pruneResults(results: ScanResultsType, removed: Set<string>, minSize: number): ScanResultsType {
		const groups = results.groups
			.map((g) => ({ ...g, files: g.files.filter((f) => !removed.has(f.path)) }))
			.filter((g) => g.files.length >= minSize);
		return {
			...results,
			groups,
			total_groups: groups.length,
			total_items: groups.reduce((sum, g) => sum + g.files.length, 0),
			wasted_bytes: groups.reduce((sum, g) => sum + g.size * (g.files.length - 1), 0),
		};
	}

	function removeFiles(toolId: string, paths: string[]) {
		const removed = new Set(paths);
		const minSize = SINGLE_FILE_TOOLS.has(toolId) ? 1 : 2;
		toolSelections[toolId] = { path: null, size: 0 };
		if (toolId !== activeTool) {
			const tool = backendState?.tools[toolId];
			if (!tool) return;
			if (tool.results) tool.results = pruneResults(tool.results, removed, minSize);
			const remaining = resultPaths(tool.results);
			tool.checked_files = tool.checked_files?.filter((p) => remaining.has(p));
			return;
		}
		if (scanResults) scanResults = pruneResults(scanResults, removed, minSize);
		const remaining = resultPaths(scanResults);
		for (const path of [...checkedFiles]) {
			if (!remaining.has(path)) checkedFiles.delete(path);
		}
		selectedFile = null;
		selectedFileSize = 0;
		updateBackendTool();
	}

	function buildActionNotice(
		verb: 'delete' | 'fix' | 'link',
		failed: { path: string; error: string }[],
		missing: string[] = [],
	): ActionNotice | null {
		const plural = (n: number) => (n === 1 ? '' : 's');
		if (failed.length > 0) {
			const details = failed.map((f) => `${f.path} — ${f.error}`);
			if (missing.length > 0) {
				details.push(`${missing.length} file${plural(missing.length)} were already gone and cleared from the list.`);
			}
			return {
				kind: 'error',
				message: `Failed to ${verb} ${failed.length} file${plural(failed.length)}.`,
				details,
			};
		}
		if (missing.length > 0) {
			const was = missing.length === 1 ? 'was' : 'were';
			const has = missing.length === 1 ? 'has' : 'have';
			return {
				kind: 'info',
				message: `${missing.length} file${plural(missing.length)} ${was} already gone and ${has} been cleared from the list.`,
			};
		}
		return null;
	}

	function buildPayload(): Parameters<typeof api.startScan>[0] {
		const cfg = toolConfigs[activeTool];
		const base: Parameters<typeof api.startScan>[0] = {
			directories: includedDirs.map((s) => s.trim()).filter(Boolean),
			exclude_directories:
				excludedDirs.map((s) => s.trim()).filter(Boolean).length > 0
					? excludedDirs.map((s) => s.trim()).filter(Boolean)
					: undefined,
			excluded_items: excludedItems.trim() || undefined,
			hide_hard_links: hideHardLinks,
			min_file_size: 8192,
			tool_id: activeTool,
		};

		switch (activeTool) {
			case 'big-files':
				return { ...base, number_of_files: cfg?.number_of_files, search_mode: cfg?.search_mode };
			case 'similar-videos':
				return {
					...base,
					tolerance: cfg?.tolerance,
					vid_hash_duration: cfg?.vid_hash_duration,
					crop_detect: cfg?.crop_detect,
				};
			case 'similar-images':
				return {
					...base,
					hash_alg: cfg?.hash_alg,
					hash_size: cfg?.hash_size,
					resize_filter: cfg?.resize_filter,
					similarity: cfg?.similarity,
				};
			case 'same-music':
				return { ...base, music_check_type: cfg?.music_check_type };
			case 'broken-files':
				return { ...base, broken_file_types: cfg?.broken_file_types };
			case 'bad-extensions':
				return { ...base, include_files_without_extension: cfg?.include_files_without_extension };
			case 'bad-names':
				return {
					...base,
					bad_name_uppercase_extension: cfg?.bad_name_uppercase_extension,
					bad_name_emoji: cfg?.bad_name_emoji,
					bad_name_spaces: cfg?.bad_name_spaces,
					bad_name_non_ascii: cfg?.bad_name_non_ascii,
					bad_name_restricted_charset: cfg?.bad_name_restricted_charset,
					bad_name_allowed_chars: cfg?.bad_name_allowed_chars,
					bad_name_dedupe_non_alnum: cfg?.bad_name_dedupe_non_alnum,
				};
			default:
				return base;
		}
	}

	// ---- State loading ----
	async function loadState() {
		try {
			const state = await api.getState();
			includedDirs = [...new Set(state.directories.included.map(normalizeDir))];
			excludedDirs = [...new Set(state.directories.excluded.map(normalizeDir))];
			excludedItems = state.directories.excluded_items;

			try {
				const defaults = await api.getDefaults();
				defaultExcludedDirs = defaults.excluded_directories;
				defaultExcludedItems = defaults.excluded_items;
				if (excludedDirs.length === 0 && excludedItems === '') {
					excludedDirs = defaults.excluded_directories;
					excludedItems = defaults.excluded_items;
				}
			} catch (e) {
				console.error('Failed to load defaults:', e);
			}

			backendState = state;
			restoreToolState(activeTool);
			stateLoaded = true;
		} catch (err) {
			console.error('Failed to load state:', err);
			scanState = 'error';
			scanError = `Failed to load saved state, reload to try again: ${err instanceof Error ? err.message : err}`;
		}
	}

	function restoreToolState(toolId: string) {
		if (!backendState) return;
		const tool = backendState.tools[toolId];
		if (!tool) {
			scanState = 'idle';
			scanResults = null;
			scanProgress = null;
			scanError = '';
			scanId = '';
			checkedFiles.clear();
			selectedFileSize = 0;
			return;
		}
		scanState = tool.status as typeof scanState;
		scanResults = tool.results ?? null;
		scanProgress = null;
		scanError = tool.error ?? '';
		scanId = tool.scan_id ?? '';
		const paths = resultPaths(scanResults);
		checkedFiles.clear();
		for (const path of tool.checked_files ?? []) {
			if (paths.has(path)) checkedFiles.add(path);
		}
		selectedFileSize = selectedFile && scanResults ? fileSizeFor(selectedFile) : 0;
		if ((scanState === 'running' || scanState === 'cancelling') && scanId) {
			startPolling();
		}
	}

	function switchTool(toolId: string) {
		stopPolling();
		flushCheckedSave();
		updateBackendTool();
		toolSelections[activeTool] = { path: selectedFile, size: selectedFileSize };
		activeTool = toolId;
		const saved = toolSelections[toolId];
		selectedFile = saved?.path ?? null;
		selectedFileSize = saved?.size ?? 0;
		restoreToolState(toolId);
	}

	// ---- Modal & preview ----
	function openModal(target: 'include' | 'exclude') {
		modalTarget = target;
		modalOpen = true;
	}

	function normalizeDir(path: string): string {
		return path.replace(/\/+$/, '') || '/';
	}

	function handleModalSelect(path: string) {
		const dir = normalizeDir(path);
		if (modalTarget === 'include') {
			if (!includedDirs.includes(dir)) includedDirs = [...includedDirs, dir];
		} else if (!excludedDirs.includes(dir)) {
			excludedDirs = [...excludedDirs, dir];
		}
	}

	function selectFile(file: string | null, size: number) {
		if (activeTool === 'empty-folders') {
			selectedFile = null;
			selectedFileSize = 0;
			return;
		}
		selectedFile = file;
		selectedFileSize = size;
		toolSelections[activeTool] = { path: file, size };
	}

	function closePreview() {
		selectedFile = null;
		selectedFileSize = 0;
		toolSelections[activeTool] = { path: null, size: 0 };
	}

	function updateBackendTool() {
		if (!backendState) return;
		backendState.tools[activeTool] = {
			status: scanState,
			results: scanResults ?? undefined,
			error: scanError || undefined,
			scan_id: scanId || undefined,
			checked_files: Array.from(checkedFiles),
		};
	}

	// ---- Polling ----
	function stopPolling() {
		pollGeneration++;
		clearTimeout(pollTimer);
	}

	function startPolling() {
		stopPolling();
		poll(pollGeneration);
	}

	async function poll(generation: number) {
		if (!scanId) return;
		try {
			const res = await api.getScanStatus(scanId);
			if (generation !== pollGeneration) return;
			scanError = '';
			if (res.status === 'running') {
				scanProgress = res.progress ?? null;
				pollTimer = setTimeout(() => poll(generation), 1000);
				return;
			}
			scanProgress = null;
			if (res.status === 'completed') {
				scanState = 'completed';
				scanResults = res.results ?? null;
			} else if (res.status === 'cancelled') {
				scanState = 'idle';
				scanResults = null;
				scanId = '';
			} else {
				scanState = 'error';
				scanError = res.status === 'not_found' ? 'Scan not found' : (res.error ?? 'Unknown error');
			}
			updateBackendTool();
		} catch (err) {
			if (generation !== pollGeneration) return;
			scanState = 'error';
			scanProgress = null;
			scanError = err instanceof Error ? err.message : 'Failed to fetch status';
			updateBackendTool();
		}
	}

	// ---- Actions ----
	async function handleDelete() {
		const toolId = activeTool;
		const files = Array.from(checkedFiles);
		if (files.length === 0) return;
		try {
			const res = await api.deleteFiles(toolId, files);
			// Files already gone from disk are cleared from the list just like deleted ones.
			removeFiles(toolId, [...res.deleted, ...res.missing]);
			actionNotices[toolId] = buildActionNotice('delete', res.failed, res.missing);
		} catch (err) {
			actionNotices[toolId] = {
				kind: 'error',
				message: err instanceof Error ? err.message : 'Failed to delete files',
			};
		}
	}

	async function handleFix() {
		const toolId = activeTool;
		const files = Array.from(checkedFiles);
		if (files.length === 0) return;
		try {
			const cfg = toolConfigs[toolId];
			const res = await api.fixFiles({
				tool_id: toolId,
				files,
				bad_name_uppercase_extension: cfg?.bad_name_uppercase_extension,
				bad_name_emoji: cfg?.bad_name_emoji,
				bad_name_spaces: cfg?.bad_name_spaces,
				bad_name_non_ascii: cfg?.bad_name_non_ascii,
				bad_name_restricted_charset: cfg?.bad_name_restricted_charset,
				bad_name_allowed_chars: cfg?.bad_name_allowed_chars,
				bad_name_dedupe_non_alnum: cfg?.bad_name_dedupe_non_alnum,
			});
			removeFiles(toolId, res.fixed);
			actionNotices[toolId] = buildActionNotice('fix', res.failed);
		} catch (err) {
			actionNotices[toolId] = {
				kind: 'error',
				message: err instanceof Error ? err.message : 'Failed to fix files',
			};
		}
	}

	async function handleLink(type: 'hard' | 'soft') {
		const toolId = activeTool;
		const files = Array.from(checkedFiles);
		if (files.length === 0) return;
		try {
			const res = await api.linkFiles({
				tool_id: toolId,
				link_type: type,
				files,
			});
			removeFiles(toolId, res.linked);
			actionNotices[toolId] = buildActionNotice('link', res.failed);
		} catch (err) {
			actionNotices[toolId] = {
				kind: 'error',
				message: err instanceof Error ? err.message : 'Failed to link files',
			};
		}
	}

	async function startScan() {
		const payload = buildPayload();
		if (payload.directories.length === 0) {
			scanError = 'Please enter at least one directory.';
			return;
		}
		stopPolling();
		scanState = 'running';
		scanId = '';
		scanError = '';
		actionNotices[activeTool] = null;
		scanResults = null;
		scanProgress = null;
		selectedFile = null;
		selectedFileSize = 0;
		const toolId = activeTool;
		try {
			const res = await api.startScan(payload);
			if (toolId !== activeTool) {
				if (backendState) backendState.tools[toolId] = { status: 'running', scan_id: res.id };
				return;
			}
			scanId = res.id;
			updateBackendTool();
			startPolling();
		} catch (err) {
			const error = err instanceof Error ? err.message : 'Failed to start scan';
			if (toolId !== activeTool) {
				if (backendState) backendState.tools[toolId] = { status: 'error', error };
				return;
			}
			scanState = 'error';
			scanError = error;
			updateBackendTool();
		}
	}

	async function cancelScan() {
		if (!scanId) return;
		const toolId = activeTool;
		scanState = 'cancelling';
		updateBackendTool();
		try {
			await api.cancelScan(scanId);
		} catch (err) {
			console.error('Failed to cancel scan:', err);
			if (toolId !== activeTool) return;
			scanState = 'running';
			updateBackendTool();
			startPolling();
		}
	}

	function toggleSidebar() {
		sidebarCollapsed = !sidebarCollapsed;
	}

	function toggleSettings() {
		showSettings = !showSettings;
	}
</script>

<div class="flex h-full w-full">
	<ToolSidebar
		{activeTool}
		collapsed={sidebarCollapsed}
		{showSettings}
		onChangeTool={switchTool}
		onToggleSettings={toggleSettings}
		onToggleCollapse={toggleSidebar}
	/>

	<div class="flex min-h-0 flex-1 flex-col overflow-hidden bg-bg">
		{#if showSettings}
			<Settings bind:excludedItems bind:hideHardLinks {defaultExcludedItems} onClose={toggleSettings} />
		{:else}
			<ScanConfig
				bind:includedDirs
				bind:excludedDirs
				bind:activeTool
				bind:toolConfig={toolConfigs[activeTool]}
				{defaultExcludedDirs}
				{scanState}
				{scanResults}
				{checkedFiles}
				onStartScan={startScan}
				onCancelScan={cancelScan}
				onAddDir={openModal}
				onDelete={handleDelete}
				onFix={handleFix}
				onLink={handleLink}
			/>

			<div class="flex min-h-0 flex-1 overflow-hidden">
				<ScanResults
					{scanState}
					{scanError}
					{scanResults}
					{scanProgress}
					{actionNotice}
					onDismissNotice={() => (actionNotices[activeTool] = null)}
					onSelectFile={selectFile}
					{checkedFiles}
					{activeTool}
				/>

				{#if selectedFile}
					<FilePreview
						{selectedFile}
						{selectedFileSize}
						groupFiles={selectedFileGroup?.files ?? []}
						groupSize={selectedFileGroup?.size ?? 0}
						{activeTool}
						onClose={closePreview}
					/>
				{/if}
			</div>
		{/if}
	</div>
</div>

<DirectoryBrowserModal open={modalOpen} onClose={() => (modalOpen = false)} onSelect={handleModalSelect} />
