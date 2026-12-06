<script setup lang="ts">
import { CheckIcon } from '@modrinth/assets'
import { computed, ref, toValue, watch } from 'vue'

import { Input } from '#ui/components/base/inputs'
import SegmentedControl from '#ui/components/base/SegmentedControl.vue'
import { useVIntl } from '#ui/composables'

import { appearanceSettingsMessages as messages } from '../messages'
import type { DynamicColorSettings } from '../providers'
import type { DynamicColorMode } from '../types'

const props = defineProps<{
	dynamicColor: DynamicColorSettings
}>()

const { formatMessage } = useVIntl()

const modeOptions: DynamicColorMode[] = ['auto', 'custom', 'brand']

const modeLabels = {
	auto: messages.dynamicColorModeAuto,
	custom: messages.dynamicColorModeCustom,
	brand: messages.dynamicColorModeBrand,
} as const

const curatedSwatches = [
	{ hex: '#1bd96a', label: messages.swatchModrinthGreen },
	{ hex: '#0ea5e9', label: messages.swatchOceanBlue },
	{ hex: '#4f7cff', label: messages.swatchCobaltIndigo },
	{ hex: '#8b5cf6', label: messages.swatchAmethystViolet },
	{ hex: '#ec4899', label: messages.swatchRoseBerry },
	{ hex: '#ef4444', label: messages.swatchCrimsonCoral },
	{ hex: '#f59e0b', label: messages.swatchAmberGold },
	{ hex: '#14b8a6', label: messages.swatchSeafoamTeal },
] as const

const selectedMode = computed<DynamicColorMode>({
	get: () => toValue(props.dynamicColor.mode.value),
	set: (mode) => {
		void props.dynamicColor.mode.update(mode)
	},
})

const externalCustomColor = computed(() => toValue(props.dynamicColor.customColor.value))
const activeSeedHex = computed(() => toValue(props.dynamicColor.activeSeedHex))
const palettePreview = computed(() => toValue(props.dynamicColor.palettePreview))

function normalizeHex(raw: string): string | null {
	const cleaned = raw.trim().replace(/^#/, '')
	if (/^[0-9a-f]{6}$/i.test(cleaned)) {
		return `#${cleaned.toLowerCase()}`
	}
	if (/^[0-9a-f]{3}$/i.test(cleaned)) {
		const expanded = cleaned
			.split('')
			.map((ch) => ch + ch)
			.join('')
			.toLowerCase()
		return `#${expanded}`
	}
	return null
}

function isLightHex(hex: string): boolean {
	const normalized = normalizeHex(hex)
	if (!normalized) return false
	const r = Number.parseInt(normalized.slice(1, 3), 16)
	const g = Number.parseInt(normalized.slice(3, 5), 16)
	const b = Number.parseInt(normalized.slice(5, 7), 16)
	return (0.299 * r + 0.587 * g + 0.114 * b) / 255 > 0.55
}

const nativePickerColor = computed(
	() => normalizeHex(externalCustomColor.value) ?? normalizeHex(activeSeedHex.value) ?? '#1bd96a',
)

const hexDraft = ref(nativePickerColor.value.toUpperCase())
const hexError = ref<string | null>(null)

watch(
	externalCustomColor,
	(next) => {
		const normalizedExternal = normalizeHex(next)
		if (!normalizedExternal) return
		if (normalizeHex(hexDraft.value) !== normalizedExternal) {
			hexDraft.value = normalizedExternal.toUpperCase()
		}
		hexError.value = null
	},
	{ immediate: true },
)

watch(selectedMode, () => {
	hexError.value = null
	hexDraft.value = nativePickerColor.value.toUpperCase()
})

function formatModeLabel(mode: DynamicColorMode): string {
	return formatMessage(modeLabels[mode])
}

function updateCustomColor(hex: string): void {
	const normalized = normalizeHex(hex)
	if (!normalized) return
	void props.dynamicColor.customColor.update(normalized)
}

function onNativeColorInput(event: Event): void {
	const value = (event.target as HTMLInputElement).value
	hexError.value = null
	hexDraft.value = value.toUpperCase()
	updateCustomColor(value)
}

function onHexFieldInput(): void {
	const trimmed = hexDraft.value.trim()
	if (!/^#?[0-9a-f]{0,6}$/i.test(trimmed)) {
		hexError.value = formatMessage(messages.dynamicColorCustomHexError)
		return
	}

	hexError.value = null
	if (/^#?[0-9a-f]{6}$/i.test(trimmed)) {
		const normalized = normalizeHex(trimmed)
		if (normalized) {
			updateCustomColor(normalized)
		}
	}
}

function commitHexDraft(): void {
	const normalized = normalizeHex(hexDraft.value)
	if (!normalized) {
		hexError.value = formatMessage(messages.dynamicColorCustomHexError)
		return
	}
	hexError.value = null
	hexDraft.value = normalized.toUpperCase()
	updateCustomColor(normalized)
}

function isSwatchSelected(hex: string): boolean {
	return nativePickerColor.value === hex.toLowerCase()
}

function selectCuratedSwatch(hex: string): void {
	hexError.value = null
	hexDraft.value = hex.toUpperCase()
	updateCustomColor(hex)
}

const paletteRoles = computed(() => [
	{
		key: 'primary',
		label: messages.dynamicColorRolePrimary,
		hex: palettePreview.value.primary,
	},
	{
		key: 'primaryContainer',
		label: messages.dynamicColorRoleContainer,
		hex: palettePreview.value.primaryContainer,
	},
	{
		key: 'secondary',
		label: messages.dynamicColorRoleSecondary,
		hex: palettePreview.value.secondary,
	},
	{
		key: 'tertiary',
		label: messages.dynamicColorRoleTertiary,
		hex: palettePreview.value.tertiary,
	},
	{
		key: 'surfaceContainer',
		label: messages.dynamicColorRoleSurface,
		hex: palettePreview.value.surfaceContainer,
	},
])
</script>

<template>
	<section>
		<div class="flex flex-col gap-1">
			<h2 class="m-0 text-xl font-semibold text-contrast">
				{{ formatMessage(messages.dynamicColorTitle) }}
			</h2>
			<p class="m-0 text-secondary">
				{{ formatMessage(messages.dynamicColorDescription) }}
			</p>
		</div>

		<div class="mt-4 max-w-full overflow-x-auto">
			<SegmentedControl
				v-model="selectedMode"
				:items="modeOptions"
				:format-label="formatModeLabel"
				:aria-label="formatMessage(messages.dynamicColorModeAriaLabel)"
			/>
		</div>

		<div
			v-if="selectedMode === 'custom'"
			class="mt-4 flex flex-col gap-4 rounded-xl border border-solid border-surface-4 bg-surface-3 p-4"
		>
			<div class="flex flex-wrap items-start gap-3">
				<div class="flex flex-col gap-1.5">
					<label for="dynamic-color-native-picker" class="text-sm font-semibold text-contrast">
						{{ formatMessage(messages.dynamicColorCustomPickerLabel) }}
					</label>
					<div
						class="relative size-9 overflow-hidden rounded-xl border border-solid border-surface-5 bg-surface-2"
					>
						<input
							id="dynamic-color-native-picker"
							type="color"
							:value="nativePickerColor"
							:aria-label="formatMessage(messages.dynamicColorCustomPickerAriaLabel)"
							class="native-color-input block h-full w-full cursor-pointer border-0 bg-transparent p-0"
							@input="onNativeColorInput"
							@change="onNativeColorInput"
						/>
					</div>
				</div>

				<div class="flex min-w-[11rem] flex-1 flex-col gap-1.5">
					<label for="dynamic-color-hex-input" class="text-sm font-semibold text-contrast">
						{{ formatMessage(messages.dynamicColorCustomHexLabel) }}
					</label>
					<Input
						id="dynamic-color-hex-input"
						v-model="hexDraft"
						size="standard"
						:maxlength="7"
						:spellcheck="false"
						autocapitalize="characters"
						:placeholder="formatMessage(messages.dynamicColorCustomHexPlaceholder)"
						:error="Boolean(hexError)"
						:aria-describedby="hexError ? 'dynamic-color-hex-error' : undefined"
						wrapper-class="w-full max-w-[14rem]"
						input-class="font-mono uppercase"
						@input="onHexFieldInput"
						@blur="commitHexDraft"
						@keydown.enter.prevent="commitHexDraft"
					/>
					<p v-if="hexError" id="dynamic-color-hex-error" role="alert" class="m-0 text-sm text-red">
						{{ hexError }}
					</p>
				</div>
			</div>

			<div class="flex flex-col gap-2">
				<span class="text-sm font-semibold text-contrast">
					{{ formatMessage(messages.dynamicColorSwatchesLabel) }}
				</span>
				<div
					class="flex flex-wrap items-center gap-2.5"
					role="group"
					:aria-label="formatMessage(messages.dynamicColorSwatchesLabel)"
				>
					<button
						v-for="swatch in curatedSwatches"
						:key="swatch.hex"
						v-tooltip="formatMessage(swatch.label)"
						type="button"
						class="relative flex size-8 cursor-pointer items-center justify-center rounded-full border border-solid border-surface-5 p-0 transition-transform hover:scale-105 focus-visible:outline-none focus-visible:ring-4 focus-visible:ring-brand-shadow active:scale-95"
						:class="
							isSwatchSelected(swatch.hex)
								? 'ring-2 ring-contrast ring-offset-2 ring-offset-surface-3'
								: ''
						"
						:style="{ backgroundColor: swatch.hex }"
						:aria-label="`${formatMessage(swatch.label)} (${swatch.hex.toUpperCase()})`"
						:aria-pressed="isSwatchSelected(swatch.hex)"
						@click="selectCuratedSwatch(swatch.hex)"
					>
						<CheckIcon
							v-if="isSwatchSelected(swatch.hex)"
							class="size-4"
							:style="{ color: isLightHex(swatch.hex) ? '#111811' : '#ffffff' }"
							aria-hidden="true"
						/>
					</button>
				</div>
			</div>
		</div>

		<div class="mt-4 rounded-xl border border-solid border-surface-4 bg-surface-3 p-3.5">
			<div class="flex flex-wrap items-center justify-between gap-2">
				<span class="text-sm font-semibold text-contrast">
					{{ formatMessage(messages.dynamicColorPaletteTitle) }}
				</span>
				<span
					class="inline-flex items-center gap-1.5 rounded-full border border-solid border-surface-5 bg-surface-2 px-2.5 py-0.5 text-xs font-medium text-secondary tabular-nums"
				>
					<span
						class="size-2.5 shrink-0 rounded-full border border-solid border-surface-5"
						:style="{ backgroundColor: activeSeedHex }"
						aria-hidden="true"
					/>
					<span class="font-mono uppercase">
						{{
							formatMessage(messages.dynamicColorSeedLabel, { hex: activeSeedHex.toUpperCase() })
						}}
					</span>
				</span>
			</div>

			<div class="mt-3 grid grid-cols-2 gap-2.5 sm:grid-cols-5">
				<div v-for="role in paletteRoles" :key="role.key" class="flex flex-col gap-1.5">
					<div
						class="h-9 w-full rounded-lg border border-solid border-surface-5"
						:style="{ backgroundColor: role.hex }"
						aria-hidden="true"
					/>
					<div class="flex flex-col">
						<span class="text-xs font-semibold leading-tight text-contrast">
							{{ formatMessage(role.label) }}
						</span>
						<span class="font-mono text-xs uppercase leading-tight text-secondary tabular-nums">
							{{ role.hex }}
						</span>
					</div>
				</div>
			</div>
		</div>
	</section>
</template>

<style scoped>
.native-color-input {
	appearance: none;
	-webkit-appearance: none;
}

.native-color-input::-webkit-color-swatch-wrapper {
	padding: 0;
}

.native-color-input::-webkit-color-swatch {
	border: 0;
	border-radius: 0;
}

.native-color-input::-moz-color-swatch {
	border: 0;
	border-radius: 0;
}

.native-color-input:focus-visible {
	outline: 3px solid var(--color-brand-shadow);
	outline-offset: -3px;
}
</style>
