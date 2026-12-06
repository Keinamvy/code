<template>
	<button
		:id="id"
		type="button"
		:role="indeterminate ? 'checkbox' : 'switch'"
		:aria-checked="indeterminate ? 'mixed' : modelValue"
		:disabled="disabled"
		class="toggle-switch group inline-flex shrink-0 touch-manipulation items-center rounded-full m-0 p-1 transition-[background-color,border-color,opacity] duration-200 cursor-pointer border border-solid border-surface-5"
		:class="[
			small ? 'h-5 !w-[40px]' : 'h-6 !w-[48px]',
			indeterminate || modelValue ? 'bg-brand' : 'bg-button-bg',
			disabled ? 'opacity-50 cursor-not-allowed' : '',
		]"
		@click="toggle"
	>
		<span
			class="toggle-thumb rounded-full transition-[transform,background-color,width,height,margin] duration-200"
			:class="[
				indeterminate
					? small
						? 'h-0.5 w-2.5 translate-x-[11px] bg-black/90'
						: 'h-0.5 w-3 translate-x-[14px] bg-black/90'
					: modelValue
						? small
							? 'h-3 w-3 translate-x-[20px] bg-black/90'
							: 'h-4 w-4 translate-x-[24px] bg-black/90'
						: small
							? 'h-3 w-3 bg-gray'
							: 'h-4 w-4 bg-gray',
				disabled
					? ''
					: indeterminate
						? 'group-hover:scale-x-110 group-active:scale-x-75'
						: small
							? 'group-hover:w-[14px] group-hover:h-[14px] group-hover:m-[-1px] group-active:w-[10px] group-active:h-[10px] group-active:m-[1px]'
							: 'group-hover:w-[18px] group-hover:h-[18px] group-hover:m-[-1px] group-active:w-[14px] group-active:h-[14px] group-active:m-[1px]',
			]"
		/>
	</button>
</template>

<script setup lang="ts">
const props = defineProps<{
	id?: string
	disabled?: boolean
	small?: boolean
	indeterminate?: boolean
}>()

const modelValue = defineModel<boolean>()

function toggle() {
	if (!props.disabled) {
		modelValue.value = !modelValue.value
	}
}
</script>

<style scoped>
html.app-frosted:not(.retro-mode) .toggle-switch {
	background-color: var(--md-sys-color-surface-container-highest);
	border-color: var(--md-sys-color-outline);
	transition:
		background-color var(--md-sys-motion-duration-fast, 150ms)
			var(--md-sys-motion-easing-standard, cubic-bezier(0.2, 0, 0, 1)),
		border-color var(--md-sys-motion-duration-fast, 150ms)
			var(--md-sys-motion-easing-standard, cubic-bezier(0.2, 0, 0, 1)),
		opacity 150ms ease;
}

html.app-frosted:not(.retro-mode) .toggle-switch:is([aria-checked='true'], [aria-checked='mixed']) {
	background-color: var(--md-sys-color-primary);
	border-color: var(--md-sys-color-primary);
}

html.app-frosted:not(.retro-mode) .toggle-switch:focus-visible {
	outline: 2px solid var(--md-sys-color-primary);
	outline-offset: 2px;
}

html.app-frosted:not(.retro-mode) .toggle-thumb {
	background-color: var(--md-sys-color-outline);
	transition:
		transform var(--md-sys-motion-duration-medium, 280ms)
			var(--md-sys-motion-easing-expressive, cubic-bezier(0.34, 1.26, 0.64, 1)),
		background-color var(--md-sys-motion-duration-fast, 150ms)
			var(--md-sys-motion-easing-standard, cubic-bezier(0.2, 0, 0, 1)),
		width var(--md-sys-motion-duration-fast, 150ms)
			var(--md-sys-motion-easing-standard, cubic-bezier(0.2, 0, 0, 1)),
		height var(--md-sys-motion-duration-fast, 150ms)
			var(--md-sys-motion-easing-standard, cubic-bezier(0.2, 0, 0, 1)),
		margin var(--md-sys-motion-duration-fast, 150ms)
			var(--md-sys-motion-easing-standard, cubic-bezier(0.2, 0, 0, 1));
}

html.app-frosted:not(.retro-mode)
	.toggle-switch:is([aria-checked='true'], [aria-checked='mixed'])
	.toggle-thumb {
	background-color: var(--md-sys-color-on-primary) !important;
}

@media (prefers-reduced-motion: reduce) {
	.toggle-switch,
	.toggle-thumb {
		transition: none !important;
	}
}
</style>
