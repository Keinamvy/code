<template>
	<button
		class="m3-big-option group flex w-full enabled:hover:cursor-pointer items-center gap-3 rounded-[20px] p-3 text-left transition-[background-color,box-shadow,filter,opacity,transform] duration-150 ease-out enabled:hover:brightness-[--hover-brightness] enabled:active:scale-[0.98] focus-visible:outline-none enabled:focus-visible:brightness-[--hover-brightness] enabled:focus-visible:ring-4 enabled:focus-visible:ring-brand-shadow disabled:cursor-not-allowed disabled:opacity-50 border-none"
		:class="
			selected
				? 'm3-big-option--selected bg-brand-highlight shadow-[inset_0_0_0_1px_var(--color-brand),0_1px_1px_rgba(0,0,0,0.12)]'
				: 'bg-surface-4 shadow-[inset_0_0_0_1px_var(--surface-5),0_1px_1px_rgba(0,0,0,0.12)]'
		"
		:disabled="disabled"
		@click="$emit('click')"
	>
		<div
			class="m3-big-option-icon flex h-14 w-14 shrink-0 items-center justify-center rounded-2xl border border-solid"
			:class="selected ? 'border-brand' : 'border-surface-5'"
		>
			<component
				:is="icon"
				class="size-8 text-secondary"
				:class="selected ? '!stroke-brand' : ''"
				stroke-width="1.5"
			/>
		</div>
		<div class="flex flex-1 flex-col gap-1">
			<span class="text-base font-semibold text-contrast">{{ title }}</span>
			<span class="text-sm font-medium text-primary">{{ description }}</span>
		</div>
		<ChevronRightIcon
			class="size-5 shrink-0 text-secondary opacity-0 transition-opacity duration-100"
			:class="{ 'group-hover:opacity-100': !disabled }"
		/>
	</button>
</template>

<script setup lang="ts">
import { ChevronRightIcon } from '@modrinth/assets'
import type { Component } from 'vue'

defineProps<{
	icon: Component
	title: string
	description: string
	selected?: boolean
	disabled?: boolean
}>()

defineEmits<{
	(e: 'click'): void
}>()
</script>

<style scoped>
html.app-frosted:not(.retro-mode) .m3-big-option {
	background-color: var(--md-sys-color-surface-container);
	border-radius: var(--md-sys-shape-corner-large, 1rem);
	box-shadow: inset 0 0 0 1px var(--md-sys-color-outline-variant);
	color: var(--md-sys-color-on-surface);
}

html.app-frosted:not(.retro-mode)
	.m3-big-option:not(:disabled):not(.m3-big-option--selected):hover {
	background-color: var(--md-sys-color-surface-container-high);
	filter: none;
}

html.app-frosted:not(.retro-mode) .m3-big-option.m3-big-option--selected {
	background-color: var(--md-sys-color-primary-container);
	box-shadow: inset 0 0 0 1.5px var(--md-sys-color-primary);
	color: var(--md-sys-color-on-primary-container);
}

html.app-frosted:not(.retro-mode) .m3-big-option.m3-big-option--selected .m3-big-option-icon {
	border-color: var(--md-sys-color-primary);
	background-color: color-mix(in srgb, var(--md-sys-color-primary) 12%, transparent);
}

html.app-frosted:not(.retro-mode) .m3-big-option.m3-big-option--selected svg {
	stroke: var(--md-sys-color-on-primary-container) !important;
}

html.app-frosted:not(.retro-mode) .m3-big-option:not(:disabled):focus-visible {
	outline: 2px solid var(--md-sys-color-primary);
	outline-offset: 2px;
	--tw-ring-shadow: 0 0 #0000;
}

@media (prefers-reduced-motion: reduce) {
	.m3-big-option {
		transition: none !important;
		transform: none !important;
	}
}
</style>
