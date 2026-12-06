<script setup lang="ts">
import {
	injectModrinthClient,
	injectModrinthServerContext,
	serverBackupsQueueQueryOptions,
	ServersManageBackupsPage,
} from '@modrinth/ui'
import { useQueryClient } from '@tanstack/vue-query'

const client = injectModrinthClient()
const { serverId, worldId, isServerRunning } = injectModrinthServerContext()
const queryClient = useQueryClient()

if (worldId.value) {
	try {
		await queryClient.ensureQueryData(
			serverBackupsQueueQueryOptions(client, serverId, worldId.value),
		)
	} catch {
		// Let mounted layouts' useQuery surface errors; do not fail route setup.
	}
}
</script>

<template>
	<div class="m3-hosting-backups-page">
		<ServersManageBackupsPage :is-server-running="isServerRunning" />
	</div>
</template>

<style scoped>
html.app-frosted:not(.retro-mode) .m3-hosting-backups-page :deep(.rounded-\[20px\].bg-surface-2),
html.app-frosted:not(.retro-mode)
	.m3-hosting-backups-page
	:deep(.rounded-2xl.border-surface-4.bg-surface-2) {
	background-color: var(--md-sys-color-surface-container);
	border: 1px solid var(--md-sys-color-outline-variant);
	border-radius: var(--md-sys-shape-corner-large-increased, 1.25rem);
}

html.app-frosted:not(.retro-mode) .m3-hosting-backups-page :deep(pre.bg-surface-3) {
	background-color: var(--md-sys-color-surface-container-low);
	border: 1px solid var(--md-sys-color-outline-variant);
	border-radius: var(--md-sys-shape-corner-medium, 0.75rem);
}
</style>
