<script lang="ts">
	import { Search, ArrowUp, ArrowDown } from '@lucide/svelte';
	import { SvelteSet } from 'svelte/reactivity';
	import type { ScanResults, ScannedFile, ScanProgress, ActionNotice } from '#lib/api.ts';
	import { formatBytes, formatDuration, formatDate } from '#lib/utils.ts';
	import { computeVirtualLayout, findVisibleRange } from '#lib/virtualList.ts';
	import Tooltip from './ui/Tooltip.svelte';
	import Checkbox from './ui/Checkbox.svelte';
	import ExifTagsCell from './ExifTagsCell.svelte';
	import ScanProgressView from './ScanProgressView.svelte';
	import ActionNoticeBar from './ActionNoticeBar.svelte';
	import { TOOL, type ToolId } from '#lib/tools.ts';
	import { COLUMNS, sortResults, splitPath } from '#lib/results.ts';

	let {
		scanState,
		scanError,
		scanResults,
		scanProgress,
		actionNotice = null,
		onDismissNotice,
		onSelectFile,
		checkedFiles,
		activeTool,
	}: {
		scanState: 'idle' | 'running' | 'cancelling' | 'completed' | 'error';
		scanError: string;
		scanResults: ScanResults | null;
		scanProgress: ScanProgress | null;
		actionNotice?: ActionNotice | null;
		onDismissNotice?: () => void;
		onSelectFile: (file: string | null, size: number) => void;
		checkedFiles: SvelteSet<string>;
		activeTool: ToolId;
	} = $props();

	let containerEl = $state<HTMLDivElement | null>(null);
	let selectedIndex = $state(-1);
	let sortKey = $state<string | null>(null);
	let sortDesc = $state(false);
	let selectedPath = $state<string | null>(null);

	let colDefs = $derived(COLUMNS[activeTool]);
	let colWidths = $state<number[]>([]);

	$effect(() => {
		colWidths = colDefs.map((c) => c.width);
		selectedIndex = -1;
		selectedPath = null;
	});

	$effect(() => {
		if (activeTool || scanState === 'running') {
			sortKey = null;
			sortDesc = false;
		}
	});

	type ListItem = { type: 'file'; file: ScannedFile; size: number } | { type: 'separator' };

	function toggleSort(key: string) {
		if (sortKey === key) {
			if (!sortDesc) {
				sortDesc = true;
			} else {
				sortKey = null;
				sortDesc = false;
			}
		} else {
			sortKey = key;
			sortDesc = false;
		}
	}

	function buildListItems(results: ScanResults | null): ListItem[] {
		if (!results) return [];
		const items: ListItem[] = [];
		const showSeparators = TOOL[activeTool].groups;
		for (let gi = 0; gi < results.groups.length; gi++) {
			const group = results.groups[gi];
			for (const file of group.files) {
				items.push({ type: 'file', file, size: file.size ?? group.size });
			}
			if (showSeparators && gi < results.groups.length - 1) {
				items.push({ type: 'separator' });
			}
		}
		return items;
	}

	let sortedResults = $derived(scanResults && sortKey ? sortResults(scanResults, sortKey, sortDesc) : scanResults);
	let listItems = $derived(buildListItems(sortedResults));

	let layout = $derived(computeVirtualLayout(listItems, (item) => (item.type === 'separator' ? 16 : 36)));

	let scrollTop = $state(0);
	let clientHeight = $state(0);
	let ticking = false;

	function handleScroll() {
		if (!ticking) {
			requestAnimationFrame(() => {
				if (containerEl) {
					scrollTop = containerEl.scrollTop;
				}
				ticking = false;
			});
			ticking = true;
		}
	}

	$effect(() => {
		if (containerEl) {
			scrollTop = containerEl.scrollTop;
			clientHeight = containerEl.clientHeight;

			const resizeObserver = new ResizeObserver(() => {
				if (containerEl) {
					clientHeight = containerEl.clientHeight;
				}
			});
			resizeObserver.observe(containerEl);

			return () => {
				resizeObserver.disconnect();
			};
		}
	});

	const BUFFER_VIEWPORT_MULTIPLIER = 1.5;

	let visibleRange = $derived.by(() => {
		const buffer = Math.max(1000, clientHeight * BUFFER_VIEWPORT_MULTIPLIER);
		const viewTop = Math.max(0, scrollTop - buffer);
		const viewBottom = scrollTop + clientHeight + buffer;
		return findVisibleRange(layout.items, viewTop, viewBottom);
	});

	let visibleItems = $derived(layout.items.slice(visibleRange.start, visibleRange.end + 1));

	$effect(() => {
		if (scanState === 'running' || scanState === 'cancelling') {
			selectedIndex = -1;
			selectedPath = null;
			checkedFiles.clear();
		}
	});

	$effect(() => {
		if (selectedPath) {
			const idx = listItems.findIndex((item) => item.type === 'file' && item.file.path === selectedPath);
			if (idx !== -1) {
				selectedIndex = idx;
			} else {
				selectedIndex = -1;
				selectedPath = null;
			}
		}
	});

	function toggleCheck(path: string) {
		if (checkedFiles.has(path)) {
			checkedFiles.delete(path);
		} else {
			checkedFiles.add(path);
		}
	}

	function handleSelect(index: number) {
		selectedIndex = index;
		containerEl?.focus();
		const item = listItems[index];
		if (item && item.type === 'file') {
			selectedPath = item.file.path;
			onSelectFile(item.file.path, item.size);
		} else {
			selectedPath = null;
			onSelectFile(null, 0);
		}
	}

	function handleKeyDown(e: KeyboardEvent) {
		if (e.key === 'ArrowDown') {
			e.preventDefault();
			const next = selectedIndex + 1;
			if (next < listItems.length) {
				handleSelect(next);
				scrollToIndex(next);
			}
		} else if (e.key === 'ArrowUp') {
			e.preventDefault();
			const prev = selectedIndex - 1;
			if (prev >= 0) {
				handleSelect(prev);
				scrollToIndex(prev);
			}
		} else if (e.key === ' ') {
			e.preventDefault();
			const item = listItems[selectedIndex];
			if (item?.type === 'file') {
				toggleCheck(item.file.path);
			}
		}
	}

	function getHeaderHeight(): number {
		const header = containerEl?.querySelector('.sticky');
		return header ? header.getBoundingClientRect().height : 0;
	}

	function scrollToIndex(index: number) {
		if (!containerEl || index < 0 || index >= layout.items.length) return;
		const item = layout.items[index];
		const headerHeight = getHeaderHeight();
		const currentScroll = containerEl.scrollTop;
		const viewportTop = currentScroll + headerHeight;
		const viewportBottom = currentScroll + clientHeight;

		const itemTop = item.top + headerHeight;
		const itemBottom = itemTop + item.height;

		if (itemTop < viewportTop) {
			containerEl.scrollTo({
				top: item.top,
				behavior: 'smooth',
			});
		} else if (itemBottom > viewportBottom) {
			containerEl.scrollTo({
				top: item.top + item.height + headerHeight - clientHeight,
				behavior: 'smooth',
			});
		}
	}

	function startResize(e: MouseEvent, colIndex: number) {
		e.preventDefault();
		const startX = e.clientX;
		const startWidth = colWidths[colIndex];
		const minW = colDefs[colIndex].minWidth;
		const body = document.body;
		const originalUserSelect = body.style.userSelect;
		body.style.userSelect = 'none';

		function onMouseMove(ev: MouseEvent) {
			const delta = ev.clientX - startX;
			colWidths[colIndex] = Math.max(minW, startWidth + delta);
		}

		function onMouseUp() {
			window.removeEventListener('mousemove', onMouseMove);
			window.removeEventListener('mouseup', onMouseUp);
			body.style.userSelect = originalUserSelect;
		}

		window.addEventListener('mousemove', onMouseMove);
		window.addEventListener('mouseup', onMouseUp);
	}

	function gridCols(): string {
		// colWidths is populated by an effect; before it runs (or mid tool-switch) it can be
		// empty or out of sync with colDefs, which would emit an invalid grid-template-columns
		// and collapse every cell into the first column. Fall back to the column defaults.
		const widths = colWidths.length === colDefs.length ? colWidths : colDefs.map((c) => c.width);
		return widths.map((w) => w + 'px').join(' ');
	}

	let scanningText = $derived(scanState === 'cancelling' ? 'Cancelling scan…' : TOOL[activeTool].scanning);
	let emptyText = $derived(TOOL[activeTool].empty);
</script>

<div
	bind:this={containerEl}
	class="flex min-h-0 flex-1 flex-col overflow-auto outline-none"
	tabindex="0"
	role="listbox"
	aria-label="Scan results"
	onkeydown={handleKeyDown}
	onscroll={handleScroll}
>
	{#if scanState === 'idle' && !scanResults}
		<div class="flex flex-1 flex-col items-center justify-center gap-3 text-text-muted">
			<Search class="h-10 w-10 opacity-30" />
			<p class="text-sm">Enter directories and click Search to begin</p>
		</div>
	{:else if scanState === 'running' || scanState === 'cancelling'}
		<ScanProgressView progress={scanProgress} text={scanningText} />
	{:else if scanState === 'error'}
		<div class="flex flex-1 flex-col items-center justify-center gap-3 p-8">
			<div
				class="w-full max-w-md rounded-lg border border-danger/30 bg-danger/10 px-4 py-3 text-center text-sm text-danger"
			>
				{scanError}
			</div>
		</div>
	{:else if scanResults}
		<div class="sticky top-0 z-10 bg-surface">
			{#if actionNotice}
				<ActionNoticeBar notice={actionNotice} onDismiss={onDismissNotice} />
			{/if}
			<!-- Stats bar -->
			<div class="flex items-center gap-6 border-b border-border px-3 py-1.5 text-xs text-text-muted">
				<span>Groups: <strong class="text-text">{scanResults.total_groups}</strong></span>
				<span>Items: <strong class="text-text">{scanResults.total_items}</strong></span>
				{#if TOOL[activeTool].groups}
					<span>Wasted: <strong class="text-text">{formatBytes(scanResults.wasted_bytes)}</strong></span>
				{/if}
				<span>Duration: <strong class="text-text">{formatDuration(scanResults.scanning_time_ms)}</strong></span>
			</div>

			{#if scanResults.groups.length > 0}
				<!-- Table header -->
				<div
					class="grid gap-3 border-b border-border px-3 py-1.5 text-xs font-medium tracking-wider text-text-muted uppercase"
					style="grid-template-columns: {gridCols()};"
				>
					{#each colDefs as col, ci (col.key)}
						<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
						<div
							class="relative flex min-w-0 items-center select-none {col.key !== 'checkbox'
								? 'cursor-pointer hover:text-text'
								: ''}"
							onclick={() => {
								if (col.key !== 'checkbox') {
									toggleSort(col.key);
								}
							}}
						>
							<span class="truncate">{col.label}</span>
							{#if sortKey === col.key}
								{#if sortDesc}
									<ArrowDown class="ml-1 h-3 w-3 shrink-0" />
								{:else}
									<ArrowUp class="ml-1 h-3 w-3 shrink-0" />
								{/if}
							{/if}
							{#if ci < colDefs.length - 1}
								<div
									class="group absolute top-0 right-0 bottom-0 z-10 flex w-3 cursor-col-resize items-center justify-center"
									role="button"
									tabindex="-1"
									aria-label="Resize column"
									onmousedown={(e) => {
										e.stopPropagation();
										startResize(e, ci);
									}}
									onclick={(e) => e.stopPropagation()}
								>
									<div class="h-6 w-px rounded-full bg-border transition-colors group-hover:bg-text-muted"></div>
								</div>
							{/if}
						</div>
					{/each}
				</div>
			{/if}
		</div>

		{#if scanResults.groups.length === 0}
			<div class="flex flex-1 flex-col items-center justify-center text-sm text-text-muted">
				{emptyText}
			</div>
		{:else}
			<!-- Table rows -->
			<div class="relative min-w-full shrink-0" style="height: {layout.totalHeight}px;">
				{#each visibleItems as renderItem (renderItem.item.type === 'file' ? renderItem.item.file.path : `sep-${renderItem.index}`)}
					{const item = $derived(renderItem.item)}
					{const i = $derived(renderItem.index)}
					<div
						style="position: absolute; top: {renderItem.top}px; left: 0; right: 0; height: {renderItem.height}px; overflow: hidden;"
					>
						{#if item.type === 'separator'}
							<div
								id="scan-item-{i}"
								class="h-full cursor-default {selectedIndex === i ? 'bg-accent/10' : ''}"
								role="option"
								tabindex="-1"
								aria-selected={selectedIndex === i}
								onclick={() => handleSelect(i)}
								onkeydown={() => {}}
							></div>
						{:else}
							{const { name, dir } = $derived(splitPath(item.file.path))}
							<div
								id="scan-item-{i}"
								class="grid h-full cursor-pointer items-center gap-3 px-2 py-1 text-sm transition-colors {selectedIndex ===
								i
									? 'bg-accent/15'
									: 'hover:bg-accent/10'}"
								style="grid-template-columns: {gridCols()};"
								role="option"
								tabindex="-1"
								aria-selected={selectedIndex === i}
								onclick={() => handleSelect(i)}
								onkeydown={() => {}}
							>
								{#each colDefs as col (col.key)}
									{#if col.key === 'checkbox'}
										<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
										<div class="flex items-center justify-center" onclick={(e) => e.stopPropagation()}>
											<Checkbox
												checked={checkedFiles.has(item.file.path)}
												onchange={() => {
													toggleCheck(item.file.path);
													handleSelect(i);
												}}
											/>
										</div>
									{:else if col.key === 'size'}
										<div class="truncate text-text">
											{formatBytes(item.size)}
										</div>
									{:else if col.key === 'dimensions'}
										<div class="truncate text-text">
											{item.file.dimensions ?? ''}
										</div>
									{:else if col.key === 'similarity'}
										<div class="truncate text-text">
											{item.file.similarity ?? ''}
										</div>
									{:else if col.key === 'exif-tags'}
										<ExifTagsCell tags={item.file.exif_tags} fallback={item.file.similarity} />
									{:else if col.key === 'filename'}
										<Tooltip class="flex min-w-0" content={name}>
											<div class="flex min-w-0 items-center">
												<span class="truncate text-text">{name}</span>
											</div>
										</Tooltip>
									{:else if col.key === 'path'}
										<Tooltip class="flex min-w-0" content={dir}>
											<div class="flex min-w-0 items-center font-mono text-xs text-text-muted">
												<span class="truncate">{dir}</span>
											</div>
										</Tooltip>
									{:else if col.key === 'modified'}
										<div class="truncate text-xs text-text-muted">
											{formatDate(item.file.modified_date)}
										</div>
									{/if}
								{/each}
							</div>
						{/if}
					</div>
				{/each}
			</div>
		{/if}
	{/if}
</div>
