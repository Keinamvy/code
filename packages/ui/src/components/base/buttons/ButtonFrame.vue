<script setup lang="ts">
import type { Component, CSSProperties } from 'vue'
import { computed, ref } from 'vue'

import type {
	ButtonColor,
	ButtonInteraction,
	ButtonNativeType,
	ButtonSize,
	ButtonType,
} from './types'

const baseClasses = [
	// Base
	'button-frame relative inline-flex min-w-0 shrink-0 items-center justify-center',
	'whitespace-nowrap border-0 no-underline',
	// Interactions
	'touch-manipulation cursor-pointer select-none transition-[background-color,color,box-shadow,filter,opacity,transform] duration-150 ease-out',
	'enabled:active:scale-[0.97]',
	// Hovering
	'[&:not(:disabled):not([aria-disabled=true]):hover]:brightness-[--hover-brightness]',
	// Accessibility
	'[&:not(:disabled):not([aria-disabled=true]):focus-visible]:brightness-[--hover-brightness] focus-visible:outline-none [&:not(:disabled):not([aria-disabled=true]):focus-visible]:ring-4 [&:not(:disabled):not([aria-disabled=true]):focus-visible]:ring-brand-shadow',
	'disabled:cursor-not-allowed disabled:opacity-50',
	'[&[aria-disabled=true]]:cursor-not-allowed [&[aria-disabled=true]]:opacity-50',
].join(' ')

const sizeClasses: Record<ButtonSize, string> = {
	xs: 'h-7 gap-1 rounded-lg px-1.5 text-sm font-semibold leading-5 [&>svg]:size-4 [&>svg]:min-h-4 [&>svg]:min-w-4 [&>svg]:shrink-0',
	sm: 'h-8 gap-1 rounded-[10px] px-1.5 text-sm font-semibold leading-5 [&>svg]:size-4 [&>svg]:min-h-4 [&>svg]:min-w-4 [&>svg]:shrink-0',
	md: 'h-9 gap-1.5 rounded-xl px-2.5 text-base font-semibold leading-5 [&>svg]:size-5 [&>svg]:min-h-5 [&>svg]:min-w-5 [&>svg]:shrink-0',
	lg: 'h-10 gap-2 rounded-[14px] px-4 text-base font-semibold leading-5 [&>svg]:size-5 [&>svg]:min-h-5 [&>svg]:min-w-5 [&>svg]:shrink-0',
	xl: 'h-12 gap-2 rounded-2xl px-3.5 text-base font-extrabold leading-5 [&>svg]:size-6 [&>svg]:min-h-6 [&>svg]:min-w-6 [&>svg]:shrink-0',
}

const iconOnlySizeClasses: Record<ButtonSize, string> = {
	xs: 'w-7 !px-0',
	sm: 'w-8 !px-0',
	md: 'w-9 !px-0',
	lg: 'w-10 !px-0',
	xl: 'w-12 !px-0',
}

const typeClasses: Record<ButtonType, string> = {
	base: 'button-frame--base bg-surface-4 text-contrast [&>svg]:text-primary',
	colored:
		'button-frame--colored bg-[--button-color] text-[var(--color-accent-contrast)] [&>svg]:text-inherit',
	'colored-text':
		'button-frame--colored-text bg-surface-4 text-[--button-color] [&>svg]:text-inherit',
	outlined:
		'button-frame--outlined bg-transparent text-[var(--button-color,var(--color-contrast))] [&>svg]:text-[var(--button-color,var(--color-base))]',
	quiet: 'button-frame--quiet bg-transparent [&>svg]:text-inherit',
}

const interactionClasses: Record<ButtonInteraction, string> = {
	surface:
		'[&:not(:disabled):not([aria-disabled=true]):hover]:bg-surface-4 [&:not(:disabled):not([aria-disabled=true]):focus-visible]:bg-surface-4',
	filled:
		'[&:not(:disabled):not([aria-disabled=true]):hover]:!bg-[--button-color] [&:not(:disabled):not([aria-disabled=true]):focus-visible]:!bg-[--button-color] [&:not(:disabled):not([aria-disabled=true]):hover]:!text-[var(--color-accent-contrast)] [&:not(:disabled):not([aria-disabled=true]):focus-visible]:!text-[var(--color-accent-contrast)]',
	none: '[&:not(:disabled):not([aria-disabled=true]):hover]:!brightness-100 [&:not(:disabled):not([aria-disabled=true]):focus-visible]:!brightness-100',
}

const colorVariables: Record<ButtonColor, string> = {
	brand: 'var(--color-brand)',
	red: 'var(--color-red)',
	orange: 'var(--color-orange)',
	green: 'var(--color-green)',
	blue: 'var(--color-blue)',
	purple: 'var(--color-purple)',
	medal_promotion: 'var(--medal-promotion-text-orange, var(--color-orange))',
}

const props = withDefaults(
	defineProps<{
		as: string | Component
		type?: ButtonType
		color?: ButtonColor
		size?: ButtonSize
		interaction?: ButtonInteraction
		iconOnly?: boolean
		circular?: boolean
		nativeType?: ButtonNativeType
	}>(),
	{
		type: 'base',
		size: 'md',
		interaction: 'surface',
		iconOnly: false,
		circular: false,
		nativeType: undefined,
	},
)

const element = ref<HTMLElement | null>(null)
const classes = computed(() => [
	baseClasses,
	typeClasses[props.type],
	props.type === 'quiet' ? interactionClasses[props.interaction] : '',
	sizeClasses[props.size],
	props.iconOnly ? iconOnlySizeClasses[props.size] : '',
	props.circular ? '!rounded-full' : '',
])
const style = computed((): CSSProperties | undefined => {
	if ((props.type === 'outlined' || props.type === 'quiet') && !props.color) return undefined
	if (
		props.type !== 'colored' &&
		props.type !== 'colored-text' &&
		props.type !== 'outlined' &&
		props.type !== 'quiet'
	)
		return undefined

	return {
		'--button-color': colorVariables[props.color ?? 'brand'],
	} as CSSProperties
})

defineExpose({ element })
</script>

<template>
	<component
		:is="as"
		ref="element"
		data-button
		:data-color="props.color ?? 'brand'"
		:data-interaction="props.type === 'quiet' ? props.interaction : undefined"
		:type="props.nativeType"
		:class="classes"
		:style="style"
	>
		<slot />
	</component>
</template>

<style scoped>
.button-frame--base,
.button-frame--colored-text {
	box-shadow:
		inset 0 0 0 1px var(--surface-5),
		0 1px 1px rgba(0, 0, 0, 0.12);
}

.button-frame--colored {
	box-shadow:
		0 0 0 1px color-mix(in srgb, var(--button-color) 30%, transparent),
		0 2px 4px rgba(0, 0, 0, 0.04),
		0 5px 8px rgba(0, 0, 0, 0.04),
		0 10px 18px rgba(0, 0, 0, 0.03),
		0 24px 48px rgba(0, 0, 0, 0.03);
}

.button-frame--colored::before {
	position: absolute;
	inset: 0;
	padding: 1px;
	pointer-events: none;
	content: '';
	border-radius: inherit;
	background: linear-gradient(180deg, rgba(255, 255, 255, 0.3), rgba(255, 255, 255, 0));
	-webkit-mask:
		linear-gradient(#000 0 0) content-box,
		linear-gradient(#000 0 0);
	-webkit-mask-composite: xor;
	mask-composite: exclude;
}

.button-frame--outlined {
	box-shadow: 0 0 0 1px var(--button-color, var(--surface-5));
}

.button-frame--quiet {
	color: var(--button-color, var(--color-base));
}

html.app-frosted:not(.retro-mode) .button-frame {
	border-radius: var(--md-sys-shape-corner-full, 9999px);
	transition:
		background-color 180ms var(--md-sys-motion-easing-standard, cubic-bezier(0.2, 0, 0, 1)),
		background-image 180ms var(--md-sys-motion-easing-standard, cubic-bezier(0.2, 0, 0, 1)),
		color 180ms var(--md-sys-motion-easing-standard, cubic-bezier(0.2, 0, 0, 1)),
		border-color 180ms var(--md-sys-motion-easing-standard, cubic-bezier(0.2, 0, 0, 1)),
		box-shadow 180ms var(--md-sys-motion-easing-standard, cubic-bezier(0.2, 0, 0, 1)),
		transform var(--md-sys-motion-duration-fast, 150ms)
			var(--md-sys-motion-easing-expressive, cubic-bezier(0.34, 1.26, 0.64, 1));
}

html.app-frosted:not(.retro-mode)
	.button-frame:not(:disabled):not([aria-disabled='true']):is(:hover, :focus-visible) {
	filter: none;
}

html.app-frosted:not(.retro-mode)
	.button-frame:not(:disabled):not([aria-disabled='true']):focus-visible {
	outline: 2px solid var(--md-sys-color-primary);
	outline-offset: 2px;
	--tw-ring-shadow: 0 0 #0000;
}

html.app-frosted:not(.retro-mode) .button-frame--base {
	background-color: var(--md-sys-color-surface-container-high);
	color: var(--md-sys-color-on-surface);
	border: 1px solid var(--md-sys-color-outline-variant);
	box-shadow: 0 1px 2px rgba(0, 0, 0, 0.06);
}

html.app-frosted:not(.retro-mode)
	.button-frame--base:not(:disabled):not([aria-disabled='true']):is(:hover, :focus-visible) {
	background-color: var(--md-sys-color-surface-container-highest);
	filter: none;
}

html.app-frosted:not(.retro-mode) .button-frame--base > svg {
	color: var(--md-sys-color-on-surface-variant);
}

html.app-frosted:not(.retro-mode) .button-frame--colored {
	box-shadow:
		inset 0 1px 0 rgba(255, 255, 255, 0.14),
		0 1px 3px rgba(0, 0, 0, 0.18);
}

html.app-frosted:not(.retro-mode) .button-frame--colored::before {
	display: none;
}

html.app-frosted:not(.retro-mode)
	.button-frame--colored:not(:disabled):not([aria-disabled='true']):is(:hover, :focus-visible) {
	background-image: linear-gradient(rgba(255, 255, 255, 0.08), rgba(255, 255, 255, 0.08));
	box-shadow:
		inset 0 1px 0 rgba(255, 255, 255, 0.22),
		0 2px 6px rgba(0, 0, 0, 0.24);
}

html.app-frosted:not(.retro-mode) .button-frame--colored[data-color='brand'] {
	background-color: var(--md-sys-color-primary);
	color: var(--md-sys-color-on-primary);
}

html.app-frosted:not(.retro-mode) .button-frame--colored[data-color='red'] {
	background-color: var(--md-sys-color-error);
	color: var(--md-sys-color-on-error);
}

html.app-frosted:not(.retro-mode) .button-frame--colored[data-color='orange'] {
	color: #140d04;
}

html.app-frosted:not(.retro-mode) .button-frame--colored[data-color='medal_promotion'] {
	background-color: var(--md-sys-color-tertiary);
	color: var(--md-sys-color-on-tertiary);
}

html.app-frosted:not(.retro-mode) .button-frame--colored[data-color='green'] {
	color: #042111;
}

html.app-frosted.light-mode:not(.retro-mode) .button-frame--colored[data-color='blue'],
html.app-frosted.light-mode:not(.retro-mode) .button-frame--colored[data-color='purple'] {
	color: #ffffff;
}

html.app-frosted:is(.dark-mode, .oled-mode):not(.retro-mode)
	.button-frame--colored[data-color='blue'] {
	color: #08192e;
}

html.app-frosted:is(.dark-mode, .oled-mode):not(.retro-mode)
	.button-frame--colored[data-color='purple'] {
	color: #1c0933;
}

html.app-frosted:not(.retro-mode) .button-frame--colored-text {
	border: 1px solid color-mix(in srgb, var(--md-sys-color-outline-variant) 70%, transparent);
	box-shadow: none;
}

html.app-frosted:not(.retro-mode)
	.button-frame--colored-text:not(:disabled):not([aria-disabled='true']):is(
		:hover,
		:focus-visible
	) {
	background-image: linear-gradient(
		color-mix(in srgb, currentColor 8%, transparent),
		color-mix(in srgb, currentColor 8%, transparent)
	);
}

html.app-frosted:not(.retro-mode) .button-frame--colored-text[data-color='brand'] {
	background-color: var(--md-sys-color-primary-container);
	color: var(--md-sys-color-on-primary-container);
}

html.app-frosted:not(.retro-mode) .button-frame--colored-text[data-color='red'] {
	background-color: var(--md-sys-color-error-container);
	color: var(--md-sys-color-on-error-container);
}

html.app-frosted.light-mode:not(.retro-mode)
	.button-frame--colored-text:not([data-color='brand']):not([data-color='red']) {
	color: var(--md-sys-color-on-surface);
	background-color: color-mix(
		in srgb,
		var(--button-color) 18%,
		var(--md-sys-color-surface-container-high)
	);
}

html.app-frosted:not(.retro-mode)
	.button-frame--colored-text:not([data-color='brand']):not([data-color='red']) {
	color: var(--button-color);
	background-color: color-mix(
		in srgb,
		var(--button-color) 16%,
		var(--md-sys-color-surface-container-high)
	);
}

html.app-frosted:not(.retro-mode) .button-frame--outlined {
	border: 1px solid var(--button-color, var(--md-sys-color-outline));
	color: var(--button-color, var(--md-sys-color-on-surface));
	box-shadow: none;
}

html.app-frosted:not(.retro-mode)
	.button-frame--outlined:not(:disabled):not([aria-disabled='true']):is(:hover, :focus-visible) {
	background-color: color-mix(in srgb, currentColor 10%, transparent);
}

html.app-frosted.light-mode:not(.retro-mode) .button-frame--outlined[data-color='brand'],
html.app-frosted.light-mode:not(.retro-mode) .button-frame--quiet[data-color='brand'] {
	color: var(--md-sys-color-primary);
}

html.app-frosted.light-mode:not(.retro-mode) .button-frame--outlined[data-color='brand'] {
	border-color: var(--md-sys-color-primary);
}

html.app-frosted.light-mode:not(.retro-mode) .button-frame--outlined[data-color='red'],
html.app-frosted.light-mode:not(.retro-mode) .button-frame--quiet[data-color='red'] {
	color: var(--md-sys-color-error);
}

html.app-frosted.light-mode:not(.retro-mode) .button-frame--outlined[data-color='red'] {
	border-color: var(--md-sys-color-error);
}

html.app-frosted.light-mode:not(.retro-mode) .button-frame--outlined[data-color='orange'],
html.app-frosted.light-mode:not(.retro-mode) .button-frame--quiet[data-color='orange'] {
	color: var(--color-orange-700);
}

html.app-frosted.light-mode:not(.retro-mode) .button-frame--outlined[data-color='orange'] {
	border-color: var(--color-orange-600);
}

html.app-frosted.light-mode:not(.retro-mode) .button-frame--outlined[data-color='medal_promotion'],
html.app-frosted.light-mode:not(.retro-mode) .button-frame--quiet[data-color='medal_promotion'] {
	color: var(--md-sys-color-tertiary);
}

html.app-frosted.light-mode:not(.retro-mode) .button-frame--outlined[data-color='medal_promotion'] {
	border-color: var(--md-sys-color-tertiary);
}

html.app-frosted.light-mode:not(.retro-mode) .button-frame--outlined[data-color='green'],
html.app-frosted.light-mode:not(.retro-mode) .button-frame--quiet[data-color='green'] {
	color: var(--color-green-800);
}

html.app-frosted.light-mode:not(.retro-mode) .button-frame--outlined[data-color='green'] {
	border-color: var(--color-green-700);
}

html.app-frosted:not(.retro-mode) .button-frame--quiet {
	color: var(--button-color, var(--md-sys-color-on-surface-variant));
}

html.app-frosted:not(.retro-mode)
	.button-frame--quiet[data-interaction='surface']:not(:disabled):not([aria-disabled='true']):is(
		:hover,
		:focus-visible
	) {
	background-color: color-mix(in srgb, var(--md-sys-color-on-surface) 8%, transparent);
	filter: none;
}

@media (prefers-reduced-motion: reduce) {
	.button-frame {
		transition: none !important;
		transform: none !important;
	}
}
</style>
