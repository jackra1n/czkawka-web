<script lang="ts">
	import {
		Copy,
		FolderOpen,
		ChartColumn,
		FileX,
		Clock,
		Images,
		Video,
		Music,
		Link,
		TriangleAlert,
		FileCode,
		Camera,
		Type,
		PanelLeft,
		PanelLeftClose,
		Settings,
	} from 'lucide-svelte';
	import { t } from '$lib/i18n.svelte';

	const tools = [
		{ id: 'duplicates', label: 'Duplicate Files', icon: Copy },
		{ id: 'empty-folders', label: 'Empty Folders', icon: FolderOpen },
		{ id: 'big-files', label: 'Big Files', icon: ChartColumn },
		{ id: 'empty-files', label: 'Empty Files', icon: FileX },
		{ id: 'temporary', label: 'Temporary Files', icon: Clock },
		{ id: 'similar-images', label: 'Similar Images', icon: Images },
		{ id: 'similar-videos', label: 'Similar Videos', icon: Video },
		{ id: 'same-music', label: 'Music Duplicates', icon: Music },
		{ id: 'invalid-symlinks', label: 'Invalid Symlinks', icon: Link },
		{ id: 'broken-files', label: 'Broken Files', icon: TriangleAlert },
		{ id: 'bad-extensions', label: 'Bad Extensions', icon: FileCode },
		{ id: 'bad-names', label: 'Bad Names', icon: Type },
		{ id: 'exif-remover', label: 'Exif Remover', icon: Camera },
	] as const;

	let {
		activeTool,
		collapsed,
		showSettings,
		onChangeTool,
		onToggleSettings,
		onToggleCollapse,
	}: {
		activeTool: string;
		collapsed: boolean;
		showSettings: boolean;
		onChangeTool: (toolId: string) => void;
		onToggleSettings: () => void;
		onToggleCollapse: () => void;
	} = $props();
</script>

<aside
	class="tool-sidebar flex shrink-0 flex-col overflow-y-auto border-r border-border bg-surface"
	class:w-max={!collapsed}
	class:w-14={collapsed}
>
	<div class="flex flex-col gap-px p-2">
		{#each tools as tool (tool.id)}
			<button
				type="button"
				aria-label={t(tool.label)}
				title={t(tool.label)}
				class="flex h-9 w-full items-center gap-2.5 rounded-md px-3 text-left text-sm whitespace-nowrap transition-colors hover:bg-surface-raised hover:text-text {tool.id ===
					activeTool && !showSettings
					? 'bg-accent/15 font-medium text-accent'
					: 'text-text-muted'}"
				onclick={() => {
					if (showSettings) onToggleSettings();
					if (tool.id !== activeTool) onChangeTool(tool.id);
				}}
			>
				<tool.icon class="h-4 w-4 shrink-0" />
				{#if !collapsed}
					<span class="tool-sidebar-label truncate leading-none">{t(tool.label)}</span>
				{/if}
			</button>
		{/each}
	</div>
	<div class="mt-auto flex flex-col gap-px p-2">
		<button
			type="button"
			onclick={onToggleSettings}
			title={t('Settings')}
			class="flex h-9 w-full items-center gap-2.5 rounded-md px-3 text-left text-sm whitespace-nowrap transition-colors hover:bg-surface-raised hover:text-text {showSettings
				? 'bg-accent/15 font-medium text-accent'
				: 'text-text-muted'}"
		>
			<Settings class="h-4 w-4 shrink-0" />
			{#if !collapsed}
				<span class="truncate leading-none">{t('Settings')}</span>
			{/if}
		</button>

		<button
			type="button"
			onclick={onToggleCollapse}
			title={collapsed ? t('Expand sidebar') : t('Collapse sidebar')}
			class="flex h-9 w-full items-center gap-2.5 rounded-md px-3 text-left text-sm whitespace-nowrap text-text-muted transition-colors hover:bg-surface-raised hover:text-text"
		>
			{#if collapsed}
				<PanelLeft class="h-4 w-4 shrink-0" />
			{:else}
				<PanelLeftClose class="h-4 w-4 shrink-0" />
				<span class="truncate leading-none">{t('Collapse')}</span>
			{/if}
		</button>
	</div>
</aside>
