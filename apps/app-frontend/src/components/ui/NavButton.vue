<template>
	<component
		:is="isLink ? RouterLink : 'button'"
		:to="isLink ? to : undefined"
		v-bind="$attrs"
		:disabled="isLink ? undefined : disabled"
		:active-class="isLink && isSubpage ? '' : undefined"
		:class="{
			'router-link-active': isPrimary && isPrimary(route),
			'subpage-active': isSubpage && isSubpage(route),
			disabled: disabled,
		}"
		class="nav-button border-none text-primary cursor-pointer w-12 rounded-full h-12 flex items-center justify-center text-2xl transition-all bg-transparent hover:bg-button-bg hover:text-contrast"
		@click="onClick"
	>
		<slot />
	</component>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import type { RouteLocationNormalizedLoaded } from 'vue-router'
import { RouterLink, useRoute } from 'vue-router'

const route = useRoute()

type RouteFunction = (route: RouteLocationNormalizedLoaded) => boolean

const props = withDefaults(
	defineProps<{
		to: (() => void) | string
		isPrimary?: RouteFunction
		isSubpage?: RouteFunction
		highlightOverride?: boolean
		disabled?: boolean
	}>(),
	{
		disabled: false,
	},
)

const isLink = computed(() => typeof props.to === 'string')

function onClick() {
	if (typeof props.to === 'function') {
		props.to()
	}
}

defineOptions({
	inheritAttrs: false,
})
</script>

<style lang="scss" scoped>
.nav-button {
	position: relative;

	&::before {
		content: '';
		position: absolute;
		inset: 0;
		background-color: var(--color-button-bg-selected);
		border-radius: 50%;
		opacity: 0;
		scale: 0.4;
		z-index: -1;
		transition:
			opacity 0.25s var(--ease-out-expo),
			scale 0.25s var(--ease-out-expo);
	}
}

.router-link-active,
.subpage-active {
	svg {
		filter: drop-shadow(0 0 0.5rem black);
	}
}

.router-link-active {
	@apply text-[--color-button-text-selected];
	&::before {
		background-color: var(--color-button-bg-selected);
		scale: 1;
		opacity: 1;
	}
}

.subpage-active {
	@apply text-contrast bg-button-bg;
}

html.app-frosted:not(.retro-mode) .nav-button {
	isolation: isolate;
	color: var(--md-sys-color-on-surface-variant);
	background-color: transparent;
	border-radius: 9999px;
	transition:
		transform 0.28s cubic-bezier(0.34, 1.56, 0.64, 1),
		color 0.16s ease,
		background-color 0.16s ease;

	&::before {
		border-radius: 9999px;
		opacity: 0;
		scale: 0.65;
		border: 1px solid transparent;
		transition:
			opacity 0.18s ease,
			scale 0.3s cubic-bezier(0.34, 1.56, 0.64, 1),
			background-color 0.16s ease,
			border-color 0.16s ease;
	}

	&:not(:disabled):not(.disabled):hover {
		background-color: transparent;
		color: var(--md-sys-color-on-surface);
		transform: scale(1.04);

		&::before {
			opacity: 1;
			scale: 1;
			border-radius: 9999px;
			background-color: color-mix(in srgb, var(--md-sys-color-on-surface) 9%, transparent);
		}
	}

	&:not(:disabled):not(.disabled):active {
		transform: scale(0.93);
	}

	&:disabled,
	&.disabled {
		opacity: 0.45;
		cursor: not-allowed;
		transform: none;
	}

	&.router-link-active,
	&.subpage-active {
		svg {
			filter: none;
		}
	}

	&.router-link-active {
		color: var(--md-sys-color-on-primary-container);
		border-radius: 9999px;

		&:not(:disabled):not(.disabled):hover {
			color: var(--md-sys-color-on-primary-container);
		}

		&::before {
			opacity: 1;
			scale: 1;
			border-radius: 9999px;
			background-color: var(--md-sys-color-primary-container);
			border-color: color-mix(in srgb, var(--md-sys-color-primary) 28%, transparent);
		}
	}

	&.subpage-active {
		background-color: transparent;
		color: var(--md-sys-color-on-secondary-container);
		border-radius: 9999px;

		&:not(:disabled):not(.disabled):hover {
			color: var(--md-sys-color-on-secondary-container);
		}

		&::before {
			opacity: 1;
			scale: 1;
			border-radius: 9999px;
			background-color: var(--md-sys-color-secondary-container);
			border-color: color-mix(in srgb, var(--md-sys-color-secondary) 24%, transparent);
		}
	}
}

@media (prefers-reduced-motion: reduce) {
	html.app-frosted:not(.retro-mode) .nav-button,
	html.app-frosted:not(.retro-mode) .nav-button::before {
		transition: none !important;
		transform: none !important;
	}

	html.app-frosted:not(.retro-mode) .nav-button:not(:disabled):not(.disabled):hover,
	html.app-frosted:not(.retro-mode) .nav-button:not(:disabled):not(.disabled):active {
		transform: none !important;
	}
}
</style>
