<template>
	<button
		v-if="action"
		:class="[baseClass, 'transition-transform active:scale-[0.95] cursor-pointer hover:underline']"
		@click="action"
	>
		<slot />
	</button>
	<div v-else :class="baseClass">
		<slot />
	</div>
</template>
<script setup lang="ts">
defineProps<{
	action?: (event: MouseEvent) => void
}>()

const baseClass =
	'tag-item-pill bg-[--_bg-color,var(--color-button-bg)] text-nowrap border-[--_bg-color,var(--surface-5)] border-[1px] border-solid px-2 py-1 leading-none rounded-full font-normal text-sm inline-flex items-center gap-1 text-[--_color,var(--color-secondary)] [&>svg]:shrink-0 [&>svg]:h-4 [&>svg]:w-4'
</script>

<style scoped>
html.app-frosted:not(.retro-mode) .tag-item-pill {
	background-color: var(--_bg-color, var(--md-sys-color-surface-container-high));
	border-color: var(--_bg-color, var(--md-sys-color-outline-variant));
	color: var(--_color, var(--md-sys-color-on-surface-variant));
}

html.app-frosted:not(.retro-mode) .tag-item-pill:focus-visible {
	outline: 2px solid var(--md-sys-color-primary);
	outline-offset: 2px;
}

@media (prefers-reduced-motion: reduce) {
	.tag-item-pill {
		transition: none !important;
		transform: none !important;
	}
}
</style>
