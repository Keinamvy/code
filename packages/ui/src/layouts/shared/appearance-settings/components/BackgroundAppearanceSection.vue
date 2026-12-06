<script setup lang="ts">
import { ImageIcon, RotateCounterClockwiseIcon, SparklesIcon } from '@modrinth/assets'
import { useMediaQuery } from '@vueuse/core'
import { computed, type CSSProperties, ref, toValue, watch } from 'vue'

import Admonition from '#ui/components/base/Admonition.vue'
import { Button } from '#ui/components/base/buttons'
import Slider from '#ui/components/base/Slider.vue'
import { useVIntl } from '#ui/composables'

import { appearanceSettingsMessages as messages } from '../messages'
import type { BackgroundSettings } from '../providers'

const props = defineProps<{
	background: BackgroundSettings
	advancedRendering: boolean
}>()

const { formatMessage } = useVIntl()
const mediaReducedTransparency = useMediaQuery('(prefers-reduced-transparency: reduce)')

const isPickingImage = ref(false)
const isClearingImage = ref(false)
const imageLoadError = ref(false)

const imagePath = computed(() => toValue(props.background.imagePath))
const previewUrl = computed(() => toValue(props.background.previewUrl))
const hasBackgroundImage = computed(() => Boolean(imagePath.value))
const showPreviewImage = computed(() => Boolean(previewUrl.value) && !imageLoadError.value)

watch(previewUrl, () => {
	imageLoadError.value = false
})

const isReducedTransparency = computed(
	() => toValue(props.background.reducedTransparency) ?? mediaReducedTransparency.value,
)
const isOpaqueFallback = computed(() => !props.advancedRendering || isReducedTransparency.value)

const blurModel = computed({
	get: () => Math.min(40, Math.max(0, Math.round(toValue(props.background.blur.value)))),
	set: (value: number) => {
		void props.background.blur.update(Math.min(40, Math.max(0, Math.round(value))))
	},
})

const glassOpacityModel = computed({
	get: () =>
		Math.min(95, Math.max(40, Math.round(toValue(props.background.glassOpacity.value) * 100))),
	set: (percent: number) => {
		const clamped = Math.min(95, Math.max(40, Math.round(percent)))
		void props.background.glassOpacity.update(Number((clamped / 100).toFixed(2)))
	},
})

const dimModel = computed({
	get: () => Math.min(80, Math.max(0, Math.round(toValue(props.background.dim.value) * 100))),
	set: (percent: number) => {
		const clamped = Math.min(80, Math.max(0, Math.round(percent)))
		void props.background.dim.update(Number((clamped / 100).toFixed(2)))
	},
})

const dimOpacity = computed(() => dimModel.value / 100)

const previewPillStyle = computed<CSSProperties>(() => {
	const borderColor = 'var(--glass-border, var(--surface-5))'
	if (isOpaqueFallback.value) {
		return {
			backgroundColor: 'var(--md-sys-color-surface-container-low, var(--surface-2))',
			borderColor,
			backdropFilter: 'none',
			WebkitBackdropFilter: 'none',
		}
	}
	return {
		backgroundColor: `color-mix(in srgb, var(--md-sys-color-surface-container-low, var(--surface-2)) ${glassOpacityModel.value}%, transparent)`,
		backgroundImage:
			'linear-gradient(180deg, rgba(var(--glass-tint-rgb, 255, 255, 255), 0.12) 0%, rgba(var(--glass-tint-rgb, 255, 255, 255), 0.04) 100%)',
		borderColor,
		boxShadow: 'var(--glass-specular, none)',
		backdropFilter: `blur(${blurModel.value}px) saturate(1.25)`,
		WebkitBackdropFilter: `blur(${blurModel.value}px) saturate(1.25)`,
	}
})

const previewPillReadout = computed(() =>
	isOpaqueFallback.value
		? formatMessage(messages.backgroundPreviewOpaqueBadge)
		: formatMessage(messages.backgroundPreviewReadout, {
				blur: blurModel.value,
				opacity: glassOpacityModel.value,
			}),
)

async function handlePickImage(): Promise<void> {
	if (isPickingImage.value || isClearingImage.value) return
	isPickingImage.value = true
	try {
		await props.background.pickImage()
	} finally {
		isPickingImage.value = false
	}
}

async function handleClearImage(): Promise<void> {
	if (!hasBackgroundImage.value || isPickingImage.value || isClearingImage.value) return
	isClearingImage.value = true
	try {
		await props.background.clearImage()
	} finally {
		isClearingImage.value = false
	}
}
</script>

<template>
	<section>
		<div class="flex flex-col gap-1">
			<h2 class="m-0 text-xl font-semibold text-contrast">
				{{ formatMessage(messages.backgroundTitle) }}
			</h2>
			<p class="m-0 text-secondary">
				{{ formatMessage(messages.backgroundDescription) }}
			</p>
		</div>

		<div
			role="img"
			:aria-label="formatMessage(messages.backgroundPreviewAriaLabel)"
			class="preview-card relative mt-4 aspect-[16/9] max-h-52 w-full overflow-hidden rounded-xl border border-solid border-surface-4 bg-surface-2"
		>
			<img
				v-if="showPreviewImage && previewUrl"
				:src="previewUrl"
				alt=""
				class="absolute inset-0 h-full w-full object-cover"
				@error="imageLoadError = true"
			/>
			<div v-else class="tonal-placeholder absolute inset-0 flex items-start justify-center pt-8">
				<div
					class="flex items-center gap-2 rounded-full bg-surface-3/80 px-3 py-1.5 text-sm font-medium text-secondary"
				>
					<ImageIcon class="size-4 shrink-0" aria-hidden="true" />
					<span>{{ formatMessage(messages.backgroundPreviewEmptyLabel) }}</span>
				</div>
			</div>

			<div
				aria-hidden="true"
				class="pointer-events-none absolute inset-0 transition-opacity duration-150"
				:style="{
					backgroundColor: 'var(--md-sys-color-scrim, #000000)',
					opacity: dimOpacity,
				}"
			/>

			<div
				class="pointer-events-none absolute inset-x-3 bottom-3 flex items-center justify-between gap-3"
			>
				<div
					class="flex min-w-0 items-center gap-2 rounded-xl border border-solid px-3.5 py-2"
					:style="previewPillStyle"
				>
					<SparklesIcon class="size-4 shrink-0 text-brand" aria-hidden="true" />
					<span class="truncate text-sm font-semibold text-contrast">
						{{ formatMessage(messages.backgroundPreviewPillLabel) }}
					</span>
					<span class="shrink-0 text-xs font-medium text-secondary tabular-nums">
						{{ previewPillReadout }}
					</span>
				</div>
			</div>
		</div>

		<div class="mt-3 flex flex-wrap items-center gap-2">
			<Button
				type="colored"
				color="brand"
				size="md"
				:loading="isPickingImage"
				:disabled="isClearingImage"
				@click="handlePickImage"
			>
				<ImageIcon aria-hidden="true" />
				{{ formatMessage(messages.backgroundChooseImage) }}
			</Button>
			<Button
				type="outlined"
				size="md"
				:loading="isClearingImage"
				:disabled="!hasBackgroundImage || isPickingImage"
				@click="handleClearImage"
			>
				<RotateCounterClockwiseIcon aria-hidden="true" />
				{{ formatMessage(messages.backgroundReset) }}
			</Button>
		</div>

		<Admonition v-if="isOpaqueFallback" type="info" class="mt-4">
			{{
				formatMessage(
					isReducedTransparency
						? messages.backgroundOpaqueFallbackReducedTransparency
						: messages.backgroundOpaqueFallbackAdvancedOff,
				)
			}}
		</Admonition>

		<div class="mt-6 flex flex-col gap-5">
			<div class="flex flex-col gap-1.5">
				<div class="flex items-baseline justify-between gap-4">
					<h3 class="m-0 text-base font-semibold text-contrast">
						{{ formatMessage(messages.backgroundBlurTitle) }}
					</h3>
					<span class="shrink-0 text-sm font-semibold text-contrast tabular-nums">
						{{ formatMessage(messages.backgroundBlurValue, { value: blurModel }) }}
					</span>
				</div>
				<p class="m-0 text-sm text-secondary">
					{{ formatMessage(messages.backgroundBlurDescription) }}
				</p>
				<Slider
					v-model="blurModel"
					:min="0"
					:max="40"
					:step="1"
					:min-label="formatMessage(messages.backgroundBlurValue, { value: 0 })"
					:max-label="formatMessage(messages.backgroundBlurValue, { value: 40 })"
					:aria-label="formatMessage(messages.backgroundBlurTitle)"
				/>
			</div>

			<div class="flex flex-col gap-1.5">
				<div class="flex items-baseline justify-between gap-4">
					<h3 class="m-0 text-base font-semibold text-contrast">
						{{ formatMessage(messages.backgroundGlassOpacityTitle) }}
					</h3>
					<span class="shrink-0 text-sm font-semibold text-contrast tabular-nums">
						{{ formatMessage(messages.backgroundPercentValue, { value: glassOpacityModel }) }}
					</span>
				</div>
				<p class="m-0 text-sm text-secondary">
					{{ formatMessage(messages.backgroundGlassOpacityDescription) }}
				</p>
				<Slider
					v-model="glassOpacityModel"
					:min="40"
					:max="95"
					:step="1"
					:min-label="formatMessage(messages.backgroundPercentValue, { value: 40 })"
					:max-label="formatMessage(messages.backgroundPercentValue, { value: 95 })"
					:aria-label="formatMessage(messages.backgroundGlassOpacityTitle)"
				/>
			</div>

			<div class="flex flex-col gap-1.5">
				<div class="flex items-baseline justify-between gap-4">
					<h3 class="m-0 text-base font-semibold text-contrast">
						{{ formatMessage(messages.backgroundDimTitle) }}
					</h3>
					<span class="shrink-0 text-sm font-semibold text-contrast tabular-nums">
						{{ formatMessage(messages.backgroundPercentValue, { value: dimModel }) }}
					</span>
				</div>
				<p class="m-0 text-sm text-secondary">
					{{ formatMessage(messages.backgroundDimDescription) }}
				</p>
				<Slider
					v-model="dimModel"
					:min="0"
					:max="80"
					:step="1"
					:min-label="formatMessage(messages.backgroundPercentValue, { value: 0 })"
					:max-label="formatMessage(messages.backgroundPercentValue, { value: 80 })"
					:aria-label="formatMessage(messages.backgroundDimTitle)"
				/>
			</div>
		</div>
	</section>
</template>

<style scoped>
.tonal-placeholder {
	background:
		radial-gradient(
			circle at 18% 24%,
			color-mix(
				in srgb,
				var(--md-sys-color-primary-container, var(--color-brand-highlight)) 60%,
				transparent
			),
			transparent 55%
		),
		radial-gradient(
			circle at 82% 76%,
			color-mix(in srgb, var(--md-sys-color-tertiary-container, var(--surface-4)) 55%, transparent),
			transparent 55%
		),
		linear-gradient(
			135deg,
			var(--md-sys-color-surface-container, var(--surface-2)) 0%,
			var(--md-sys-color-surface-container-high, var(--surface-3)) 100%
		);
}
</style>
