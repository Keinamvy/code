<template>
	<nav
		ref="scrollContainer"
		class="option-group card-shadow relative flex w-fit overflow-x-auto rounded-full bg-bg-raised p-1 text-sm font-bold"
	>
		<Button
			v-for="(option, index) in options"
			:key="`option-group-${index}`"
			ref="optionButtons"
			type="quiet"
			interaction="none"
			class="option-group-btn z-[1] !h-auto !gap-2 !rounded-full !px-4 !py-2"
			:class="{
				'option-group-btn--selected !text-brand': modelValue === option,
				'!text-primary': modelValue !== option,
			}"
			@click="setOption(option)"
		>
			<slot :option="option" :selected="modelValue === option" />
		</Button>
		<div
			class="option-group-indicator navtabs-transition pointer-events-none absolute h-[calc(100%-0.5rem)] overflow-hidden rounded-full bg-button-bgSelected p-1"
			:style="{
				left: sliderLeftPx,
				top: sliderTopPx,
				right: sliderRightPx,
				bottom: sliderBottomPx,
				opacity: initialized ? 1 : 0,
			}"
			aria-hidden="true"
		></div>
	</nav>
</template>

<script setup lang="ts" generic="T">
import { computed, onMounted, ref, watch } from 'vue'

import Button from './buttons/Button.vue'

const modelValue = defineModel<T>({ required: true })

const props = defineProps<{
	options: T[]
}>()

const scrollContainer = ref<HTMLElement | null>(null)

const sliderLeft = ref(4)
const sliderTop = ref(4)
const sliderRight = ref(4)
const sliderBottom = ref(4)

const sliderLeftPx = computed(() => `${sliderLeft.value}px`)
const sliderTopPx = computed(() => `${sliderTop.value}px`)
const sliderRightPx = computed(() => `${sliderRight.value}px`)
const sliderBottomPx = computed(() => `${sliderBottom.value}px`)

const optionButtons = ref()

const initialized = ref(false)

function setOption(option: T) {
	modelValue.value = option
}

watch(modelValue, () => {
	startAnimation(props.options.indexOf(modelValue.value))
})

function startAnimation(index: number) {
	const el = optionButtons.value[index]?.element

	if (!el || !el.offsetParent) return

	const newValues = {
		left: el.offsetLeft,
		top: el.offsetTop,
		right: el.offsetParent.offsetWidth - el.offsetLeft - el.offsetWidth,
		bottom: el.offsetParent.offsetHeight - el.offsetTop - el.offsetHeight,
	}

	if (sliderLeft.value === 4 && sliderRight.value === 4) {
		sliderLeft.value = newValues.left
		sliderRight.value = newValues.right
		sliderTop.value = newValues.top
		sliderBottom.value = newValues.bottom
	} else {
		const delay = 200

		if (newValues.left < sliderLeft.value) {
			sliderLeft.value = newValues.left
			setTimeout(() => {
				sliderRight.value = newValues.right
			}, delay)
		} else {
			sliderRight.value = newValues.right
			setTimeout(() => {
				sliderLeft.value = newValues.left
			}, delay)
		}

		if (newValues.top < sliderTop.value) {
			sliderTop.value = newValues.top
			setTimeout(() => {
				sliderBottom.value = newValues.bottom
			}, delay)
		} else {
			sliderBottom.value = newValues.bottom
			setTimeout(() => {
				sliderTop.value = newValues.top
			}, delay)
		}
	}
	initialized.value = true
}

onMounted(() => {
	startAnimation(props.options.indexOf(modelValue.value))
})
</script>

<style scoped>
.navtabs-transition {
	transition:
		all 150ms cubic-bezier(0.4, 0, 0.2, 1),
		opacity 250ms cubic-bezier(0.5, 0, 0.2, 1) 50ms;
}

.card-shadow {
	box-shadow: var(--shadow-card);
}

html.app-frosted:not(.retro-mode) .option-group {
	background-color: var(--md-sys-color-surface-container-high);
	border: 1px solid var(--md-sys-color-outline-variant);
	box-shadow: none;
}

html.app-frosted:not(.retro-mode) .option-group-indicator {
	background-color: var(--md-sys-color-primary-container);
	box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.14);
}

html.app-frosted:not(.retro-mode) .option-group-btn {
	color: var(--md-sys-color-on-surface-variant) !important;
}

html.app-frosted:not(.retro-mode) .option-group-btn.option-group-btn--selected {
	color: var(--md-sys-color-on-primary-container) !important;
}

html.app-frosted:not(.retro-mode) .navtabs-transition {
	transition:
		left var(--md-sys-motion-duration-medium, 280ms)
			var(--md-sys-motion-easing-expressive, cubic-bezier(0.34, 1.26, 0.64, 1)),
		right var(--md-sys-motion-duration-medium, 280ms)
			var(--md-sys-motion-easing-expressive, cubic-bezier(0.34, 1.26, 0.64, 1)),
		top var(--md-sys-motion-duration-medium, 280ms)
			var(--md-sys-motion-easing-expressive, cubic-bezier(0.34, 1.26, 0.64, 1)),
		bottom var(--md-sys-motion-duration-medium, 280ms)
			var(--md-sys-motion-easing-expressive, cubic-bezier(0.34, 1.26, 0.64, 1)),
		opacity 200ms var(--md-sys-motion-easing-standard, cubic-bezier(0.2, 0, 0, 1));
}

@media (prefers-reduced-motion: reduce) {
	.navtabs-transition {
		transition: none !important;
		transition-delay: 0s !important;
	}
}
</style>
