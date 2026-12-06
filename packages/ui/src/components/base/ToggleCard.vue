<script setup lang="ts">
import { computed, useId } from 'vue'

import SmartClickable from './SmartClickable.vue'
import Toggle from './Toggle.vue'

const props = defineProps<{
	disabled?: boolean
	toggleDisabled?: boolean
}>()

const value = defineModel<boolean>({ required: true })

const baseId = useId()
const toggleId = computed(() => `toggle-card-toggle-${baseId}`)
const isToggleLocked = computed(() => !!props.disabled || (!!props.toggleDisabled && value.value))

function toggle() {
	if (isToggleLocked.value) return
	value.value = !value.value
}
</script>

<template>
	<SmartClickable
		class="m3-toggle-card flex w-full flex-col overflow-clip rounded-2xl border border-solid border-surface-4 bg-surface-3"
		:disabled="isToggleLocked"
	>
		<template #clickable>
			<button
				aria-hidden="true"
				tabindex="-1"
				:disabled="isToggleLocked"
				class="flex h-full w-full"
				:class="isToggleLocked ? 'cursor-not-allowed' : 'cursor-pointer'"
				@click="toggle"
			/>
		</template>
		<div class="grid w-full grid-cols-[1fr_auto] items-center gap-6 p-4">
			<div>
				<slot :toggle-id="toggleId" />
			</div>
			<div>
				<slot name="toggle" :disabled="isToggleLocked">
					<Toggle
						:id="toggleId"
						v-model="value"
						:disabled="isToggleLocked"
						class="smart-clickable:allow-pointer-events"
					/>
				</slot>
			</div>
		</div>
		<Transition name="toggle-card-content">
			<div v-if="value && $slots.expanded" class="smart-clickable:allow-pointer-events">
				<div>
					<div
						class="m3-toggle-card-sub border-0 border-t border-solid border-surface-4 bg-surface-2 p-4"
					>
						<slot name="expanded" />
					</div>
				</div>
			</div>
		</Transition>
		<div
			v-if="$slots.footer"
			class="m3-toggle-card-footer smart-clickable:allow-pointer-events border-0 border-t bg-surface-3 border-solid border-surface-4 px-4 py-3"
		>
			<slot name="footer" />
		</div>
	</SmartClickable>
</template>
<style scoped>
.toggle-card-content-enter-active,
.toggle-card-content-leave-active {
	display: grid;
	grid-template-rows: 1fr;
	transition: grid-template-rows 0.25s var(--ease-out-expo);

	& > div {
		grid-row: 1 / span 2;
	}
}

.toggle-card-content-enter-from,
.toggle-card-content-leave-to {
	grid-template-rows: 0fr;
}

html.app-frosted:not(.retro-mode) .m3-toggle-card {
	background-color: var(--glass-surface-card);
	border-color: var(--glass-border);
	border-radius: var(--md-sys-shape-corner-large, 1rem);
	color: var(--md-sys-color-on-surface);
	box-shadow: var(--glass-specular), var(--shadow-card);
	backdrop-filter: blur(var(--glass-card-blur)) saturate(1.25);
	-webkit-backdrop-filter: blur(var(--glass-card-blur)) saturate(1.25);
}

html.app-frosted:not(.retro-mode) .m3-toggle-card-sub {
	background-color: var(--glass-surface-card-low);
	border-top-color: var(--glass-border);
}

html.app-frosted:not(.retro-mode) .m3-toggle-card-footer {
	background-color: var(--glass-surface-card-hover);
	border-top-color: var(--glass-border);
}

html.app-frosted.app-frosted-opaque:not(.retro-mode) .m3-toggle-card {
	background-color: var(--md-sys-color-surface-container);
	border-color: var(--md-sys-color-outline-variant);
	backdrop-filter: none;
	-webkit-backdrop-filter: none;
}

html.app-frosted.app-frosted-opaque:not(.retro-mode) .m3-toggle-card-sub {
	background-color: var(--md-sys-color-surface-container-low);
	border-top-color: var(--md-sys-color-outline-variant);
}

html.app-frosted.app-frosted-opaque:not(.retro-mode) .m3-toggle-card-footer {
	background-color: var(--md-sys-color-surface-container-high);
	border-top-color: var(--md-sys-color-outline-variant);
}

@media (prefers-reduced-transparency: reduce) {
	html.app-frosted:not(.retro-mode) .m3-toggle-card {
		background-color: var(--md-sys-color-surface-container);
		border-color: var(--md-sys-color-outline-variant);
		backdrop-filter: none;
		-webkit-backdrop-filter: none;
	}

	html.app-frosted:not(.retro-mode) .m3-toggle-card-sub {
		background-color: var(--md-sys-color-surface-container-low);
		border-top-color: var(--md-sys-color-outline-variant);
	}

	html.app-frosted:not(.retro-mode) .m3-toggle-card-footer {
		background-color: var(--md-sys-color-surface-container-high);
		border-top-color: var(--md-sys-color-outline-variant);
	}
}

@media (prefers-reduced-motion: reduce) {
	.toggle-card-content-enter-active,
	.toggle-card-content-leave-active {
		transition: none !important;
	}
}
</style>
