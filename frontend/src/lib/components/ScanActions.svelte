<script lang="ts">
	import { ChevronDown, Trash2, Pencil, Sparkles, Link, Link2 } from '@lucide/svelte';
	import { SvelteSet } from 'svelte/reactivity';
	import type { ScanResults, ScannedFile } from '#lib/api.ts';
	import ConfirmModal from './ConfirmModal.svelte';
	import { TOOL, type ToolId } from '#lib/tools.ts';
	import { pixelCount } from '#lib/results.ts';

	let {
		scanResults,
		checkedFiles,
		activeTool,
		onDelete,
		onFix,
		onLink,
	}: {
		scanResults: ScanResults | null;
		checkedFiles: SvelteSet<string>;
		activeTool: ToolId;
		onDelete: () => void;
		onFix: () => void;
		onLink: (type: 'hard' | 'soft') => void;
	} = $props();

	let selectOpen = $state(false);
	let showDeleteConfirm = $state(false);
	let showFixConfirm = $state(false);
	let showLinkConfirm = $state<'hard' | 'soft' | null>(null);

	const hasResults = $derived(!!scanResults && scanResults.groups.length > 0);
	const hasChecked = $derived(checkedFiles.size > 0);

	const fix = $derived(TOOL[activeTool].fix);
	const showLinkButtons = $derived(TOOL[activeTool].groups);
	const fixLabel = $derived(fix === 'clean' ? 'Clean' : 'Rename');
	const FixIcon = $derived(fix === 'clean' ? Sparkles : Pencil);
	const fixConfirmTitle = $derived(fix === 'clean' ? 'Clean EXIF Data' : 'Rename Files');
	const fixConfirmMessage = $derived(
		fix === 'clean'
			? `Are you sure you want to remove EXIF data from ${checkedFiles.size} selected file${checkedFiles.size === 1 ? '' : 's'}?`
			: `Are you sure you want to rename ${checkedFiles.size} selected file${checkedFiles.size === 1 ? '' : 's'}?`,
	);

	const linkConfirmMessage = $derived.by(() => {
		const n = checkedFiles.size;
		const kind = showLinkConfirm === 'hard' ? 'hardlinks' : 'softlinks (symlinks)';
		const message = `Replace ${n} checked file${n === 1 ? '' : 's'} with ${kind} to an unchecked file in the same group?`;
		return activeTool === 'duplicates'
			? message
			: `${message} These files are only similar, so the content of the checked files will be lost.`;
	});

	function closeDropdown() {
		selectOpen = false;
	}

	$effect(() => {
		if (selectOpen) {
			const handler = (e: MouseEvent) => {
				if (!(e.target as HTMLElement).closest('.select-dropdown')) {
					selectOpen = false;
				}
			};
			const id = setTimeout(() => window.addEventListener('click', handler), 0);
			return () => {
				clearTimeout(id);
				window.removeEventListener('click', handler);
			};
		}
	});

	function selectAll() {
		if (!scanResults) return;
		for (const group of scanResults.groups) {
			for (const file of group.files) {
				checkedFiles.add(file.path);
			}
		}
		closeDropdown();
	}

	function unselectAll() {
		checkedFiles.clear();
		closeDropdown();
	}

	function invertSelection() {
		if (!scanResults) return;
		for (const group of scanResults.groups) {
			for (const file of group.files) {
				if (checkedFiles.has(file.path)) {
					checkedFiles.delete(file.path);
				} else {
					checkedFiles.add(file.path);
				}
			}
		}
		closeDropdown();
	}

	function selectAllExcept(isBetter: (file: ScannedFile, kept: ScannedFile) => boolean) {
		if (!scanResults) return;
		for (const group of scanResults.groups) {
			const kept = group.files.reduce((best, file) => (isBetter(file, best) ? file : best));
			for (const file of group.files) {
				if (file === kept) checkedFiles.delete(file.path);
				else checkedFiles.add(file.path);
			}
		}
		closeDropdown();
	}

	const byDate = (a: ScannedFile, b: ScannedFile) => (a.modified_date ?? 0) - (b.modified_date ?? 0);
	const bySize = (a: ScannedFile, b: ScannedFile) =>
		pixelCount(a.dimensions) - pixelCount(b.dimensions) || (a.size ?? 0) - (b.size ?? 0);
	const byPath = (a: ScannedFile, b: ScannedFile) => a.path.length - b.path.length;

	type SelectOption = { type: 'item'; label: string; action: () => void } | { type: 'separator' };

	const selectOptions: SelectOption[] = [
		{ type: 'item', label: 'Select all', action: selectAll },
		{ type: 'item', label: 'Unselect all', action: unselectAll },
		{ type: 'item', label: 'Invert selection', action: invertSelection },
		{ type: 'separator' },
		{ type: 'item', label: 'Select all except oldest', action: () => selectAllExcept((f, k) => byDate(f, k) < 0) },
		{ type: 'item', label: 'Select all except newest', action: () => selectAllExcept((f, k) => byDate(f, k) > 0) },
		{ type: 'separator' },
		{ type: 'item', label: 'Select all except biggest', action: () => selectAllExcept((f, k) => bySize(f, k) > 0) },
		{ type: 'item', label: 'Select all except smallest', action: () => selectAllExcept((f, k) => bySize(f, k) < 0) },
		{ type: 'separator' },
		{
			type: 'item',
			label: 'Select all except shortest path',
			action: () => selectAllExcept((f, k) => byPath(f, k) < 0),
		},
		{
			type: 'item',
			label: 'Select all except longest path',
			action: () => selectAllExcept((f, k) => byPath(f, k) > 0),
		},
	];
</script>

<div class="flex items-center gap-2">
	<div class="select-dropdown relative">
		<button
			type="button"
			onclick={() => (selectOpen = !selectOpen)}
			disabled={!hasResults}
			class="inline-flex items-center gap-1.5 rounded-md border border-border bg-surface-raised px-3 py-1.5 text-sm font-medium text-text transition-colors hover:bg-surface disabled:cursor-not-allowed disabled:opacity-50"
		>
			Select
			<ChevronDown class="h-4 w-4 text-text-muted" />
		</button>
		{#if selectOpen}
			<div class="absolute right-0 z-20 mt-1 w-60 overflow-hidden rounded-md border border-border bg-surface shadow-lg">
				{#each selectOptions as option, i (option.type === 'separator' ? `sep-${i}` : option.label)}
					{#if option.type === 'separator'}
						<div class="my-1 h-px bg-border"></div>
					{:else}
						<button
							type="button"
							onclick={option.action}
							class="w-full px-3 py-2 text-left text-sm text-text transition-colors hover:bg-surface-raised"
						>
							{option.label}
						</button>
					{/if}
				{/each}
			</div>
		{/if}
	</div>

	{#if fix}
		<button
			type="button"
			onclick={() => (showFixConfirm = true)}
			disabled={!hasChecked}
			class="inline-flex items-center gap-1.5 rounded-md border border-accent/30 bg-accent/10 px-3 py-1.5 text-sm font-medium text-accent transition-colors hover:bg-accent/20 disabled:cursor-not-allowed disabled:opacity-50"
		>
			<FixIcon class="h-4 w-4" />
			{fixLabel}
		</button>
	{/if}

	{#if showLinkButtons}
		<button
			type="button"
			onclick={() => (showLinkConfirm = 'hard')}
			disabled={!hasChecked}
			class="inline-flex items-center gap-1.5 rounded-md border border-accent/30 bg-accent/10 px-3 py-1.5 text-sm font-medium text-accent transition-colors hover:bg-accent/20 disabled:cursor-not-allowed disabled:opacity-50"
		>
			<Link2 class="h-4 w-4" />
			Hardlink
		</button>
		<button
			type="button"
			onclick={() => (showLinkConfirm = 'soft')}
			disabled={!hasChecked}
			class="inline-flex items-center gap-1.5 rounded-md border border-accent/30 bg-accent/10 px-3 py-1.5 text-sm font-medium text-accent transition-colors hover:bg-accent/20 disabled:cursor-not-allowed disabled:opacity-50"
		>
			<Link class="h-4 w-4" />
			Softlink
		</button>
	{/if}

	<button
		type="button"
		onclick={() => (showDeleteConfirm = true)}
		disabled={!hasChecked}
		class="inline-flex items-center gap-1.5 rounded-md border border-danger/30 bg-danger/10 px-3 py-1.5 text-sm font-medium text-danger transition-colors hover:bg-danger/20 disabled:cursor-not-allowed disabled:opacity-50"
	>
		<Trash2 class="h-4 w-4" />
		Delete
	</button>
</div>

<ConfirmModal
	open={showDeleteConfirm}
	title="Delete Files"
	message={`Are you sure you want to delete ${checkedFiles.size} selected file${checkedFiles.size === 1 ? '' : 's'}? This action cannot be undone.`}
	confirmText="Delete"
	cancelText="Cancel"
	onConfirm={() => {
		showDeleteConfirm = false;
		onDelete();
	}}
	onCancel={() => (showDeleteConfirm = false)}
/>

<ConfirmModal
	open={showFixConfirm}
	title={fixConfirmTitle}
	message={fixConfirmMessage}
	confirmText={fixLabel}
	cancelText="Cancel"
	onConfirm={() => {
		showFixConfirm = false;
		onFix();
	}}
	onCancel={() => (showFixConfirm = false)}
/>

<ConfirmModal
	open={showLinkConfirm !== null}
	title={showLinkConfirm === 'hard' ? 'Create Hardlinks' : 'Create Softlinks'}
	message={linkConfirmMessage}
	confirmText={showLinkConfirm === 'hard' ? 'Hardlink' : 'Softlink'}
	cancelText="Cancel"
	onConfirm={() => {
		const type = showLinkConfirm;
		showLinkConfirm = null;
		if (type) onLink(type);
	}}
	onCancel={() => (showLinkConfirm = null)}
/>
