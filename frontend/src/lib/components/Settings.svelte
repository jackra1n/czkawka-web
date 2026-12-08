<script lang="ts">
	import Checkbox from './ui/Checkbox.svelte';
	import { ArrowLeft, Settings2, FolderX, EyeOff, RotateCcw } from 'lucide-svelte';
	import { locale, setLocale, t, type Locale } from '$lib/i18n.svelte';

	let {
		excludedItems = $bindable<string>(),
		hideHardLinks = $bindable<boolean>(),
		defaultExcludedItems = '',
		onClose,
	}: {
		excludedItems: string;
		hideHardLinks: boolean;
		defaultExcludedItems?: string;
		onClose: () => void;
	} = $props();

	function resetToDefaults() {
		if (defaultExcludedItems) {
			excludedItems = defaultExcludedItems;
		}
		hideHardLinks = true;
	}
</script>

<div class="flex h-full flex-col bg-bg">
	<!-- Header Bar -->
	<header
		class="flex min-h-14 shrink-0 flex-wrap items-center justify-between gap-2 border-b border-border bg-surface px-3 py-2 sm:px-6"
	>
		<div class="flex items-center gap-2.5">
			<Settings2 class="h-4.5 w-4.5 text-accent" />
			<h2 class="text-sm font-semibold text-text">{t('Global Settings')}</h2>
		</div>
		<div class="flex flex-wrap items-center justify-end gap-2 sm:gap-3">
			<button
				type="button"
				onclick={resetToDefaults}
				class="flex items-center gap-1.5 rounded-md border border-border bg-surface-raised/40 px-3 py-1.5 text-xs font-medium text-text-muted transition-all hover:border-accent/40 hover:bg-surface-raised hover:text-accent"
			>
				<RotateCcw class="h-3.5 w-3.5" />
				{t('Reset to defaults')}
			</button>
			<button
				type="button"
				onclick={onClose}
				class="group flex items-center gap-2 rounded-md border border-border bg-surface-raised/50 px-3 py-1.5 text-xs font-medium text-text-muted transition-all hover:border-text-muted/30 hover:bg-surface-raised hover:text-text"
			>
				<ArrowLeft class="h-3.5 w-3.5 transition-transform group-hover:-translate-x-0.5" />
				{t('Back to tools')}
			</button>
		</div>
	</header>

	<!-- Content Area -->
	<div class="flex-1 overflow-y-auto p-6">
		<div class="mx-auto flex w-full max-w-3xl flex-col gap-6">
			<section class="flex flex-col gap-4 rounded-xl border border-border bg-surface p-6 shadow-md">
				<h3 class="text-xs font-semibold tracking-wider text-text uppercase">{t('界面语言 / Language')}</h3>
				<label for="interface-language" class="sr-only">{t('界面语言 / Language')}</label>
				<select
					id="interface-language"
					value={locale.value}
					onchange={(event) => setLocale(event.currentTarget.value as Locale)}
					class="w-full max-w-xs rounded-lg border border-border bg-surface-raised px-3.5 py-2.5 text-sm text-text focus:border-accent focus:ring-1 focus:ring-accent focus:outline-none"
				>
					<option value="zh-CN">{t('简体中文')}</option>
					<option value="en">{t('English')}</option>
				</select>
			</section>

			<!-- Card 1: Exclusions -->
			<section
				class="flex flex-col gap-5 rounded-xl border border-border bg-surface p-6 shadow-md transition-all hover:border-border/80"
			>
				<div class="flex items-center gap-2 border-b border-border/60 pb-3">
					<FolderX class="h-4 w-4 text-text-muted" />
					<h3 class="text-xs font-semibold tracking-wider text-text uppercase">{t('Scan Exclusions')}</h3>
				</div>

				<div class="flex flex-col gap-2">
					<label for="settings-excluded-items" class="text-xs font-medium text-text-muted">{t('Excluded items')}</label>
					<input
						id="settings-excluded-items"
						type="text"
						bind:value={excludedItems}
						placeholder="*/.git/*,*/node_modules/*"
						class="w-full rounded-lg border border-border bg-surface-raised px-3.5 py-2.5 text-sm text-text transition-all placeholder:text-text-muted focus:border-accent focus:ring-1 focus:ring-accent focus:outline-none"
					/>
					<span class="text-xs leading-relaxed text-text-muted">
						{t(
							'Comma-separated wildcard patterns (e.g. */.git/*, *.tmp). Files or folders matching these patterns will be skipped during scanning.',
						)}
					</span>
				</div>
			</section>

			<!-- Card 2: Duplicate Resolution -->
			<section
				class="flex flex-col gap-5 rounded-xl border border-border bg-surface p-6 shadow-md transition-all hover:border-border/80"
			>
				<div class="flex items-center gap-2 border-b border-border/60 pb-3">
					<EyeOff class="h-4 w-4 text-text-muted" />
					<h3 class="text-xs font-semibold tracking-wider text-text uppercase">{t('Result Filters')}</h3>
				</div>

				<div
					class="flex items-start gap-3 rounded-lg border border-border/55 bg-surface-raised/40 p-4 transition-colors hover:bg-surface-raised/60"
				>
					<div class="pt-0.5">
						<Checkbox checked={hideHardLinks} onchange={(v) => (hideHardLinks = v)} />
					</div>
					<div class="flex flex-col gap-1">
						<span class="text-sm font-medium text-text">{t('Hide hard links')}</span>
						<span class="text-xs leading-relaxed text-text-muted">
							{t(
								'When multiple duplicate files are hard links pointing to the exact same underlying disk data, only one of them will be listed in the duplicate results. Enabling this keeps your list clean and prevents you from resolving the same files multiple times.',
							)}
						</span>
					</div>
				</div>
			</section>
		</div>
	</div>
</div>
