<template>
	<CollapsibleAdmonition
		v-if="reason === 'quarantined'"
		v-model="expanded"
		type="warning"
		:header="title"
	>
		<div
			class="m3-unavailable-body flex flex-col gap-2 bg-bg-orange pb-4 pl-12 pr-4 leading-tight text-contrast/85"
		>
			<span>{{ formatSharedInstanceUnavailable(reason, manager, role) }}</span>
			<!-- eslint-disable-next-line vue/no-v-html -->
			<div
				v-if="showLockReason"
				class="m3-lock-reason markdown-body break-words rounded-xl bg-black/20 px-4 py-3 [&>:first-child]:mt-0 [&>:last-child]:mb-0"
				v-html="renderedLockReason"
			/>
			<div v-if="showDeleteAction" class="mt-2">
				<Button type="colored" color="orange" size="lg" @click="emit('delete')">
					<TrashIcon aria-hidden="true" />
					{{ formatMessage(messages.deleteInstance) }}
				</Button>
			</div>
		</div>
	</CollapsibleAdmonition>
	<Admonition
		v-else
		type="warning"
		:header="title"
		:dismissible="dismissible"
		@dismiss="emit('dismiss')"
	>
		{{ formatSharedInstanceUnavailable(reason ?? null, manager, role) }}
	</Admonition>
</template>

<script setup lang="ts">
import { TrashIcon } from '@modrinth/assets'
import { Admonition, Button, CollapsibleAdmonition, defineMessages, useVIntl } from '@modrinth/ui'
import { renderString } from '@modrinth/utils/parse'
import { computed, ref } from 'vue'

import type { SharedInstanceUnavailableReason } from '@/helpers/install'
import {
	sharedInstanceUnavailableTitleMessage,
	useSharedInstanceErrors,
} from '@/helpers/shared-instance-errors'

import type { SharedInstanceRole } from './types'

const props = defineProps<{
	reason?: SharedInstanceUnavailableReason | null
	manager?: string | null
	role?: SharedInstanceRole | null
	lockReason?: string | null
	dismissible?: boolean
}>()

const emit = defineEmits<{
	dismiss: []
	delete: []
}>()

const { formatMessage } = useVIntl()
const { formatSharedInstanceUnavailable } = useSharedInstanceErrors()

const expanded = ref(true)
const title = computed(() =>
	formatMessage(sharedInstanceUnavailableTitleMessage(props.reason ?? null, props.role)),
)
const isOwnerLock = computed(() => props.reason === 'quarantined' && props.role === 'owner')
const showDeleteAction = computed(() => props.reason === 'quarantined' && !isOwnerLock.value)
const showLockReason = computed(() => isOwnerLock.value && !!props.lockReason)
const renderedLockReason = computed(() => renderString(props.lockReason ?? ''))

const messages = defineMessages({
	deleteInstance: {
		id: 'instance.locked.delete-button',
		defaultMessage: 'Delete instance',
	},
})
</script>

<style scoped>
html.app-frosted:not(.retro-mode) .m3-unavailable-body {
	background-color: color-mix(
		in srgb,
		var(--color-orange) 12%,
		var(--md-sys-color-surface-container)
	);
	color: var(--md-sys-color-on-surface);
}

html.app-frosted:not(.retro-mode) .m3-lock-reason {
	background-color: var(--md-sys-color-surface-container-low);
	border: 1px solid color-mix(in srgb, var(--color-orange) 35%, var(--md-sys-color-outline-variant));
	border-radius: var(--md-sys-shape-corner-medium, 0.75rem);
	color: var(--md-sys-color-on-surface);
}
</style>
