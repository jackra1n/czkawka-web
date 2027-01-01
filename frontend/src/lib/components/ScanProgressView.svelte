<script lang="ts">
	import type { ScanProgress } from '#lib/api.ts';

	let { progress, text }: { progress: ScanProgress | null; text: string } = $props();

	function percent(p: ScanProgress): number {
		if (p.entries_to_check > 0) {
			return Math.min(99, Math.round((p.entries_checked / p.entries_to_check) * 100));
		}
		if (p.max_stage_idx > 0) {
			return Math.min(99, Math.round((p.current_stage_idx / (p.max_stage_idx + 1)) * 100));
		}
		return 0;
	}

	function detail(p: ScanProgress): string {
		if (p.entries_to_check > 0) {
			return `${p.entries_checked.toLocaleString()} / ${p.entries_to_check.toLocaleString()}`;
		}
		if (p.entries_checked > 0) {
			return `${p.entries_checked.toLocaleString()} found`;
		}
		return '';
	}
</script>

<div class="flex flex-1 flex-col items-center justify-center gap-4 px-8">
	{#if progress}
		<div class="w-full max-w-md space-y-3">
			<div class="flex items-center justify-between text-sm">
				<span class="text-text">{progress.stage_label}</span>
				{#if progress.max_stage_idx > 0}
					<span class="text-xs text-text-muted">
						Stage {progress.current_stage_idx + 1} / {progress.max_stage_idx + 1}
					</span>
				{/if}
			</div>
			<div class="h-2 w-full overflow-hidden rounded-full bg-surface-raised">
				<div
					class="h-full rounded-full bg-accent transition-all duration-300 ease-out"
					style="width: {percent(progress)}%"
				></div>
			</div>
			<div class="flex items-center justify-between text-xs text-text-muted">
				<span>{detail(progress)}</span>
				<span>{percent(progress)}%</span>
			</div>
		</div>
	{:else}
		<div class="h-8 w-8 animate-spin rounded-full border-2 border-border border-t-accent"></div>
		<p class="text-sm text-text-muted">{text}</p>
	{/if}
</div>
