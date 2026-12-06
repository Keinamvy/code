<template>
	<button
		type="button"
		class="group bg-transparent border-none p-0 m-0 flex items-center text-left gap-3 checkbox-outer outline-offset-4 text-contrast"
		:disabled="disabled"
		:class="
			disabled
				? 'cursor-not-allowed opacity-50'
				: 'cursor-pointer hover:brightness-[--hover-brightness] focus-visible:brightness-[--hover-brightness]'
		"
		:aria-label="description || label || undefined"
		:aria-checked="indeterminate ? 'mixed' : modelValue"
		role="checkbox"
		@click="toggle"
	>
		<span
			class="checkbox-box aspect-square flex shrink-0 items-center justify-center border-[1px] border-solid"
			:class="[
				color === 'white'
					? {
							'checkbox-box--white w-6 h-6 rounded-lg': true,
							'checkbox-box--checked bg-contrast border-contrast text-surface-4': modelValue,
							'bg-transparent border-primary text-primary': !modelValue,
							'group-active:scale-95': !disabled,
						}
					: {
							'checkbox-box--brand w-5 h-5 rounded-md': true,
							'checkbox-box--checked bg-brand border-button-border text-brand-inverted': modelValue,
							'bg-surface-2 border-surface-5 text-primary': !modelValue,
							'checkbox-shadow group-active:scale-95': !disabled,
						},
			]"
		>
			<MinusIcon v-if="indeterminate" aria-hidden="true" stroke-width="3" />
			<CheckIcon v-else-if="modelValue" aria-hidden="true" stroke-width="3" />
		</span>
		<!-- aria-hidden is set so screenreaders only use the <button>'s aria-label -->
		<span v-if="label" :class="labelClass" aria-hidden="true">
			{{ label }}
		</span>
		<slot v-else />
	</button>
</template>
<script setup lang="ts">
import { CheckIcon, MinusIcon } from '@modrinth/assets'
import type { HTMLAttributes } from 'vue'

const emit = defineEmits<{
	'update:modelValue': [modelValue: boolean, event?: MouseEvent]
}>()

const props = withDefaults(
	defineProps<{
		label?: string
		labelClass?: HTMLAttributes['class']
		disabled?: boolean
		description?: string
		modelValue: boolean
		clickEvent?: () => void
		indeterminate?: boolean
		color?: 'brand' | 'white'
	}>(),
	{
		label: '',
		labelClass: '',
		disabled: false,
		description: '',
		modelValue: false,
		clickEvent: () => {},
		indeterminate: false,
		color: 'brand',
	},
)

function toggle(event: MouseEvent) {
	if (!props.disabled) {
		emit('update:modelValue', !props.modelValue, event)
	}
}
</script>

<style lang="scss" scoped>
.checkbox-shadow {
	box-shadow: 1px 1px 2px 0 rgba(0, 0, 0, 0.08);
}

html.app-frosted:not(.retro-mode) .checkbox-box {
	transition:
		background-color 150ms var(--md-sys-motion-easing-standard, cubic-bezier(0.2, 0, 0, 1)),
		border-color 150ms var(--md-sys-motion-easing-standard, cubic-bezier(0.2, 0, 0, 1)),
		transform 150ms var(--md-sys-motion-easing-expressive, cubic-bezier(0.34, 1.26, 0.64, 1));
}

html.app-frosted:not(.retro-mode) .checkbox-box--brand.checkbox-box--checked {
	background-color: var(--md-sys-color-primary);
	border-color: var(--md-sys-color-primary);
	color: var(--md-sys-color-on-primary);
}

html.app-frosted:not(.retro-mode) .checkbox-box--brand:not(.checkbox-box--checked) {
	background-color: var(--md-sys-color-surface-container-high);
	border-color: var(--md-sys-color-outline);
	color: var(--md-sys-color-on-surface-variant);
}

html.app-frosted:not(.retro-mode) .checkbox-outer:focus-visible {
	outline: none;
}

html.app-frosted:not(.retro-mode) .checkbox-outer:focus-visible .checkbox-box {
	outline: 2px solid var(--md-sys-color-primary);
	outline-offset: 2px;
}

@media (prefers-reduced-motion: reduce) {
	.checkbox-box {
		transition: none !important;
		transform: none !important;
	}
}
</style>
