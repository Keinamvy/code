<script setup lang="ts">
import { TagItem } from '@modrinth/ui'
import { onBeforeUnmount, onMounted, ref } from 'vue'

import InstanceCardView from '@/components/ui/library/instance-group/instance-card-view.vue'
import { gatherDuration } from '@/components/ui/library/instance-group/use-instance-drag-gather'
import type { GameInstance } from '@/helpers/types'

const props = withDefaults(
	defineProps<{
		instance: GameInstance
		count?: number
	}>(),
	{
		count: 1,
	},
)

const showGatheredCount = ref(false)
let countTimer: number | undefined

onMounted(() => {
	if (props.count <= 1 || window.matchMedia('(prefers-reduced-motion: reduce)').matches) {
		showGatheredCount.value = true
		return
	}

	countTimer = window.setTimeout(() => {
		showGatheredCount.value = true
		countTimer = undefined
	}, gatherDuration - 150)
})

onBeforeUnmount(() => {
	if (countTimer !== undefined) {
		clearTimeout(countTimer)
	}
})
</script>

<template>
	<div aria-hidden="true" class="m3-drag-preview-stack relative w-full select-none">
		<div
			v-if="count > 1"
			class="m3-drag-stack-back absolute inset-x-3 -bottom-2 top-2 rounded-[20px] border border-solid border-surface-5 bg-surface-2 shadow-md motion-safe:transition-opacity motion-safe:duration-200 motion-safe:delay-100 motion-safe:ease-out"
			:class="showGatheredCount ? 'opacity-60' : 'opacity-0'"
		/>
		<div
			v-if="count > 1"
			class="m3-drag-stack-mid absolute inset-x-1.5 -bottom-1 top-1 rounded-[20px] border border-solid border-surface-4 bg-surface-3 shadow-md motion-safe:transition-opacity motion-safe:duration-150 motion-safe:ease-out"
			:class="showGatheredCount ? 'opacity-80' : 'opacity-0'"
		/>
		<InstanceCardView :instance="instance" class="m3-drag-preview-card opacity-90 shadow-lg">
			<template #overlay>
				<TagItem
					v-if="count > 1"
					class="m3-drag-count-badge !absolute right-3 top-3 z-[2] border-surface-5 bg-surface-2 font-semibold tabular-nums text-contrast motion-safe:transition-opacity motion-safe:duration-150 motion-safe:ease-out"
				>
					{{ count }}
				</TagItem>
			</template>
		</InstanceCardView>
	</div>
</template>

<style scoped>
html.app-frosted:not(.retro-mode) .m3-drag-stack-back {
	background-color: var(--md-sys-color-surface-container-low);
	border-color: var(--glass-border);
	border-radius: var(--md-sys-shape-corner-large-increased, 1.25rem);
}

html.app-frosted:not(.retro-mode) .m3-drag-stack-mid {
	background-color: var(--md-sys-color-surface-container-high);
	border-color: var(--glass-border);
	border-radius: var(--md-sys-shape-corner-large-increased, 1.25rem);
}

html.app-frosted:not(.retro-mode) .m3-drag-preview-stack .m3-drag-preview-card {
	background-color: var(--glass-surface-elevated);
	border-color: var(--glass-border);
	box-shadow: var(--glass-specular), var(--shadow-floating);
	backdrop-filter: blur(var(--glass-blur)) saturate(1.25);
	-webkit-backdrop-filter: blur(var(--glass-blur)) saturate(1.25);
	opacity: 1;
}

html.app-frosted:not(.retro-mode) .m3-drag-count-badge {
	background-color: var(--md-sys-color-primary-container);
	color: var(--md-sys-color-on-primary-container);
	border-color: transparent;
	border-radius: var(--md-sys-shape-corner-full, 9999px);
	box-shadow: var(--shadow-card);
}

html.app-frosted.app-frosted-opaque:not(.retro-mode) .m3-drag-preview-stack .m3-drag-preview-card {
	background-color: var(--md-sys-color-surface-container-high);
	backdrop-filter: none;
	-webkit-backdrop-filter: none;
}

@media (prefers-reduced-transparency: reduce) {
	html.app-frosted:not(.retro-mode) .m3-drag-preview-stack .m3-drag-preview-card {
		background-color: var(--md-sys-color-surface-container-high);
		backdrop-filter: none;
		-webkit-backdrop-filter: none;
	}
}

@media (prefers-reduced-motion: reduce) {
	html.app-frosted:not(.retro-mode) .m3-drag-stack-back,
	html.app-frosted:not(.retro-mode) .m3-drag-stack-mid,
	html.app-frosted:not(.retro-mode) .m3-drag-preview-card,
	html.app-frosted:not(.retro-mode) .m3-drag-count-badge {
		transition: none !important;
	}
}
</style>
