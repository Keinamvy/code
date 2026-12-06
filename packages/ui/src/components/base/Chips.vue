<template>
	<div class="chips" role="radiogroup" :aria-label="ariaLabel">
		<Button
			v-for="item in items"
			:key="formatLabel(item)"
			v-tooltip="isDisabled(item) ? disabledTooltip : undefined"
			role="radio"
			:aria-checked="selected === item"
			:disabled="isDisabled(item)"
			class="btn !brightness-100 hover:!brightness-125"
			:class="{
				selected: selected === item,
				capitalize: capitalize,
				'!px-2.5 !py-1.5': size === 'small',
			}"
			@click="toggleItem(item)"
		>
			<CheckIcon
				v-if="selected === item && !hideCheckmarkIcon"
				class="!text-brand"
				aria-hidden="true"
			/>
			<span>{{ formatLabel(item) }}</span>
		</Button>
	</div>
</template>

<script setup lang="ts" generic="T">
import { CheckIcon } from '@modrinth/assets'

import Button from './buttons/Button.vue'

const props = withDefaults(
	defineProps<{
		items: T[]
		formatLabel?: (item: T) => string
		neverEmpty?: boolean
		capitalize?: boolean
		size?: 'standard' | 'small'
		ariaLabel?: string
		disabledItems?: T[]
		disabledTooltip?: string
		hideCheckmarkIcon?: boolean
	}>(),
	{
		neverEmpty: true,
		// Intentional any type, as this default should only be used for primitives (string or number)
		formatLabel: (item) => item.toString(),
		capitalize: true,
		size: 'standard',
	},
)

const selected = defineModel<T | null>()

// If one always has to be selected, default to the first one
if (props.items.length > 0 && props.neverEmpty && !selected.value) {
	selected.value = props.items[0]
}

function isDisabled(item: T): boolean {
	return props.disabledItems?.includes(item) ?? false
}

function toggleItem(item: T) {
	if (isDisabled(item)) return
	if (selected.value === item && !props.neverEmpty) {
		selected.value = null
	} else {
		selected.value = item
	}
}
</script>

<style lang="scss" scoped>
.chips {
	display: flex;
	grid-gap: 0.5rem;
	flex-wrap: wrap;

	.btn {
		border: 1px solid transparent;
		&.capitalize {
			text-transform: capitalize;
		}

		svg {
			width: 1em;
			height: 1em;
		}

		&:focus-visible {
			outline: 0.25rem solid var(--color-focus-ring);
		}
	}

	.selected {
		color: var(--color-brand);
		background-color: var(--color-brand-highlight);
		border: 1px solid var(--color-brand);
	}
}

html.app-frosted:not(.retro-mode) .chips {
	.btn {
		border-radius: var(--md-sys-shape-corner-full, 9999px);
		background-color: var(--md-sys-color-surface-container-high);
		border: 1px solid var(--md-sys-color-outline-variant);
		color: var(--md-sys-color-on-surface);

		&:hover:not(:disabled) {
			filter: none !important;
			background-color: var(--md-sys-color-surface-container-highest);
		}

		&:focus-visible {
			outline: 2px solid var(--md-sys-color-primary);
			outline-offset: 2px;
		}
	}

	.selected {
		color: var(--md-sys-color-on-primary-container);
		background-color: var(--md-sys-color-primary-container);
		border-color: transparent;

		svg {
			color: var(--md-sys-color-on-primary-container) !important;
		}

		&:hover:not(:disabled) {
			background-color: var(--md-sys-color-primary-container);
		}
	}
}

@media (prefers-reduced-motion: reduce) {
	.chips .btn {
		transition: none !important;
		transform: none !important;
	}
}
</style>
