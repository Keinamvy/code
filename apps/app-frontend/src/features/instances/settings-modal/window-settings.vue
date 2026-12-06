<script setup lang="ts">
import { defineMessages, injectNotificationManager, Input, Toggle, useVIntl } from '@modrinth/ui'
import { useQuery, useQueryClient } from '@tanstack/vue-query'
import { platform } from '@tauri-apps/plugin-os'
import { computed, ref } from 'vue'

import { edit } from '@/helpers/instance'
import { appSettingsQueryOptions } from '@/helpers/settings.ts'
import type { GameInstance } from '@/helpers/types'
import { instanceKeys } from '@/pages/instance/query-options'

import { injectInstanceSettings } from './instance-settings-context'
import SettingsSourceHeader from './settings-source-header.vue'
import { useSettingsSource } from './use-settings-source'

const { instance } = injectInstanceSettings()
const { handleError } = injectNotificationManager()
const { formatMessage } = useVIntl()
const queryClient = useQueryClient()
const isLinux = platform() === 'linux'
const savingXwayland = ref(false)

const settingsQuery = useQuery(appSettingsQueryOptions())
await settingsQuery.suspense().catch(handleError)

const defaultFullscreen = computed(() => settingsQuery.data.value?.force_fullscreen ?? false)
const defaultResolution = computed(
	() => (settingsQuery.data.value?.game_resolution.slice() ?? [0, 0]) as [number, number],
)

const {
	source,
	values: windowSettings,
	update,
	debouncedField,
} = useSettingsSource<{
	fullscreen: boolean | null
	resolution: [number, number] | null
}>({
	read: (current) => ({
		fullscreen: current.force_fullscreen ?? null,
		resolution: current.game_resolution ?? null,
	}),
	write: (value) => ({
		force_fullscreen: value.fullscreen,
		game_resolution: value.resolution,
	}),
	defaults: () => ({
		fullscreen: defaultFullscreen.value,
		resolution: defaultResolution.value,
	}),
})

const fullscreen = computed(() => windowSettings.value.fullscreen ?? defaultFullscreen.value)
const resolution = computed(() => windowSettings.value.resolution ?? defaultResolution.value)

function isDimension(value: number | undefined): value is number {
	return typeof value === 'number' && Number.isFinite(value)
}

function saveResolution() {
	if (!isDimension(width.model) || !isDimension(height.model)) return
	update({ resolution: [width.model, height.model] })
}

const width = debouncedField<number | undefined>(() => resolution.value[0], saveResolution)
const height = debouncedField<number | undefined>(() => resolution.value[1], saveResolution)
const useXwayland = computed(() => instance.value.use_xwayland ?? false)

async function setUseXwayland(enabled: boolean) {
	if (!isLinux || savingXwayland.value) return

	const instanceId = instance.value.id
	const detailKey = instanceKeys.detail(instanceId)
	const listKey = instanceKeys.list()
	const previousValue = instance.value.use_xwayland ?? false
	const applyValue = (current: GameInstance): GameInstance => ({
		...current,
		use_xwayland: enabled,
	})

	savingXwayland.value = true
	await Promise.all([
		queryClient.cancelQueries({ queryKey: detailKey }),
		queryClient.cancelQueries({ queryKey: listKey }),
	])
	queryClient.setQueryData<GameInstance>(detailKey, (current) =>
		applyValue(current ?? instance.value),
	)
	queryClient.setQueryData<GameInstance[]>(listKey, (instances) =>
		instances?.map((candidate) =>
			candidate.id === instanceId ? applyValue(candidate) : candidate,
		),
	)

	try {
		await edit(instanceId, { use_xwayland: enabled })
	} catch (error) {
		const rollback = (current: GameInstance): GameInstance => ({
			...current,
			use_xwayland: previousValue,
		})
		queryClient.setQueryData<GameInstance>(detailKey, (current) =>
			current ? rollback(current) : current,
		)
		queryClient.setQueryData<GameInstance[]>(listKey, (instances) =>
			instances?.map((candidate) =>
				candidate.id === instanceId ? rollback(candidate) : candidate,
			),
		)
		handleError(error as Error)
	} finally {
		savingXwayland.value = false
		await Promise.all([
			queryClient.invalidateQueries({ queryKey: detailKey, exact: true }),
			queryClient.invalidateQueries({ queryKey: listKey, exact: true }),
		])
	}
}

const messages = defineMessages({
	settingsHeading: {
		id: 'instance.settings.tabs.window.settings-heading',
		defaultMessage: 'Window settings',
	},
	fullscreen: {
		id: 'instance.settings.tabs.window.fullscreen',
		defaultMessage: 'Fullscreen',
	},
	fullscreenDescription: {
		id: 'instance.settings.tabs.window.fullscreen.description',
		defaultMessage: 'Make the game start in full screen when launched (using options.txt).',
	},
	width: {
		id: 'instance.settings.tabs.window.width',
		defaultMessage: 'Width',
	},
	widthDescription: {
		id: 'instance.settings.tabs.window.width.description',
		defaultMessage: 'The width of the game window when launched.',
	},
	enterWidth: {
		id: 'instance.settings.tabs.window.width.enter',
		defaultMessage: 'Enter width...',
	},
	height: {
		id: 'instance.settings.tabs.window.height',
		defaultMessage: 'Height',
	},
	heightDescription: {
		id: 'instance.settings.tabs.window.height.description',
		defaultMessage: 'The height of the game window when launched.',
	},
	enterHeight: {
		id: 'instance.settings.tabs.window.height.enter',
		defaultMessage: 'Enter height...',
	},
	useXwayland: {
		id: 'instance.settings.tabs.window.use-xwayland',
		defaultMessage: 'Use XWayland (legacy)',
	},
	useXwaylandDescription: {
		id: 'instance.settings.tabs.window.use-xwayland.description',
		defaultMessage:
			'Launch this instance through XWayland instead of native Wayland. Useful as a fallback for older Minecraft versions or mods that do not support Wayland.',
	},
})
</script>

<template>
	<div class="flex flex-col gap-6">
		<SettingsSourceHeader
			v-model="source"
			tab="window"
			:title="formatMessage(messages.settingsHeading)"
		/>

		<div
			class="flex flex-col gap-6 transition-opacity motion-reduce:transition-none"
			:class="{ 'opacity-60': source === 'app' }"
			:inert="source === 'app'"
		>
			<div class="m3-settings-section flex items-center gap-4 justify-between">
				<div class="flex flex-col gap-1">
					<h2 class="m-0 text-lg font-semibold text-contrast">
						{{ formatMessage(messages.fullscreen) }}
					</h2>
					<p class="m-0">
						{{ formatMessage(messages.fullscreenDescription) }}
					</p>
				</div>
				<Toggle
					id="fullscreen"
					:model-value="fullscreen"
					@update:model-value="(value) => update({ fullscreen: value })"
				/>
			</div>

			<div class="m3-settings-section flex items-center gap-4 justify-between">
				<div class="flex flex-col gap-1">
					<h2 class="m-0 text-lg font-semibold text-contrast">
						{{ formatMessage(messages.width) }}
					</h2>
					<p class="m-0">
						{{ formatMessage(messages.widthDescription) }}
					</p>
				</div>
				<Input
					id="width"
					:model-value="width.model"
					autocomplete="off"
					:disabled="fullscreen"
					type="number"
					:placeholder="formatMessage(messages.enterWidth)"
					@focus="width.onFocus"
					@blur="width.onBlur"
					@update:model-value="
						(value) => (width.model = typeof value === 'number' ? value : undefined)
					"
				/>
			</div>

			<div class="m3-settings-section flex items-center gap-4 justify-between">
				<div class="flex flex-col gap-1">
					<h2 class="m-0 text-lg font-semibold text-contrast">
						{{ formatMessage(messages.height) }}
					</h2>
					<p class="m-0">
						{{ formatMessage(messages.heightDescription) }}
					</p>
				</div>
				<Input
					id="height"
					:model-value="height.model"
					autocomplete="off"
					:disabled="fullscreen"
					type="number"
					:placeholder="formatMessage(messages.enterHeight)"
					@focus="height.onFocus"
					@blur="height.onBlur"
					@update:model-value="
						(value) => (height.model = typeof value === 'number' ? value : undefined)
					"
				/>
			</div>
		</div>

		<div v-if="isLinux" class="m3-settings-section flex items-center gap-4 justify-between">
			<div class="flex flex-col gap-1">
				<h2 class="m-0 text-lg font-semibold text-contrast">
					{{ formatMessage(messages.useXwayland) }}
				</h2>
				<p class="m-0">
					{{ formatMessage(messages.useXwaylandDescription) }}
				</p>
			</div>
			<Toggle
				id="use-xwayland"
				:model-value="useXwayland"
				:disabled="savingXwayland"
				@update:model-value="setUseXwayland"
			/>
		</div>
	</div>
</template>

<style scoped>
html.app-frosted:not(.retro-mode) .m3-settings-section {
	padding: 1rem 1.125rem;
	background-color: var(--md-sys-color-surface-container);
	border: 1px solid var(--md-sys-color-outline-variant);
	border-radius: var(--md-sys-shape-corner-large, 1rem);
}
</style>
