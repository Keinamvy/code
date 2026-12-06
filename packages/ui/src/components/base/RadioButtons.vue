<template>
	<div class="flex flex-col gap-1">
		<button
			v-for="(item, index) in items"
			:key="`radio-button-${index}`"
			class="m3-radio-btn p-0 py-2 px-2 w-fit border-0 font-medium flex gap-2 transition-all items-center cursor-pointer active:scale-95 hover:bg-button-bg rounded-xl"
			:class="{
				'm3-radio-btn--selected text-contrast bg-button-bg': selected === item,
				'text-primary bg-transparent': selected !== item,
			}"
			@click="selected = item"
		>
			<RadioButtonCheckedIcon
				v-if="selected === item"
				class="m3-radio-btn-check text-brand h-5 w-5"
			/>
			<RadioButtonIcon v-else class="h-5 w-5" />
			<slot :item="item" />
		</button>
	</div>
</template>
<script setup lang="ts" generic="T">
import { RadioButtonCheckedIcon, RadioButtonIcon } from '@modrinth/assets'
import { computed } from 'vue'

const props = withDefaults(
	defineProps<{
		modelValue: T
		items: T[]
		forceSelection?: boolean
	}>(),
	{
		forceSelection: false,
	},
)

const emit = defineEmits(['update:modelValue'])

const selected = computed({
	get() {
		return props.modelValue
	},
	set(value) {
		emit('update:modelValue', value)
	},
})

if (props.items.length > 0 && props.forceSelection && !props.modelValue) {
	selected.value = props.items[0]
}
</script>

<style scoped>
html.app-frosted:not(.retro-mode) .m3-radio-btn {
	border-radius: var(--md-sys-shape-corner-full, 9999px);
	padding-inline: 0.75rem;
	color: var(--md-sys-color-on-surface-variant);
}

html.app-frosted:not(.retro-mode) .m3-radio-btn:hover:not(.m3-radio-btn--selected) {
	background-color: color-mix(in srgb, var(--md-sys-color-on-surface) 8%, transparent);
	color: var(--md-sys-color-on-surface);
}

html.app-frosted:not(.retro-mode) .m3-radio-btn.m3-radio-btn--selected {
	background-color: var(--md-sys-color-primary-container);
	color: var(--md-sys-color-on-primary-container);
}

html.app-frosted:not(.retro-mode) .m3-radio-btn-check {
	color: var(--md-sys-color-on-primary-container);
}

html.app-frosted:not(.retro-mode) .m3-radio-btn:focus-visible {
	outline: 2px solid var(--md-sys-color-primary);
	outline-offset: 2px;
}

@media (prefers-reduced-motion: reduce) {
	.m3-radio-btn {
		transition: none !important;
		transform: none !important;
	}
}
</style>
