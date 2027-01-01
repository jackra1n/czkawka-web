<script lang="ts">
	import { X, TriangleAlert, Info } from '@lucide/svelte';
	import type { ActionNotice } from '#lib/api.ts';

	let { notice, onDismiss }: { notice: ActionNotice; onDismiss?: () => void } = $props();
</script>

<div
	class="flex items-start gap-2 border-b px-3 py-2 text-xs {notice.kind === 'error'
		? 'border-danger/30 bg-danger/10 text-danger'
		: 'border-accent/30 bg-accent/10 text-text'}"
>
	{#if notice.kind === 'error'}
		<TriangleAlert class="mt-0.5 h-3.5 w-3.5 shrink-0" />
	{:else}
		<Info class="mt-0.5 h-3.5 w-3.5 shrink-0 text-accent" />
	{/if}
	<div class="min-w-0 flex-1">
		<p class="font-medium">{notice.message}</p>
		{#if notice.details && notice.details.length > 0}
			<ul class="mt-1 space-y-0.5 text-text-muted">
				{#each notice.details.slice(0, 5) as detail (detail)}
					<li class="truncate font-mono">{detail}</li>
				{/each}
				{#if notice.details.length > 5}
					<li>…and {notice.details.length - 5} more</li>
				{/if}
			</ul>
		{/if}
	</div>
	<button
		type="button"
		onclick={() => onDismiss?.()}
		class="shrink-0 text-text-muted transition-colors hover:text-text"
		aria-label="Dismiss"
	>
		<X class="h-3.5 w-3.5" />
	</button>
</div>
