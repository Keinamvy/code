<script setup lang="ts">
import {
	injectModrinthClient,
	injectModrinthServerContext,
	ServersManageAccessPage,
} from '@modrinth/ui'
import { useQueryClient } from '@tanstack/vue-query'

const client = injectModrinthClient()
const { serverId } = injectModrinthServerContext()
const queryClient = useQueryClient()

try {
	await Promise.all([
		queryClient.ensureQueryData({
			queryKey: ['servers', 'users', 'v1', serverId],
			queryFn: () => client.archon.server_users_v1.list(serverId),
			staleTime: 30_000,
		}),
		queryClient.ensureQueryData({
			queryKey: ['servers', 'v1', 'detail', serverId],
			queryFn: () => client.archon.servers_v1.get(serverId),
			staleTime: 30_000,
		}),
	])
} catch {
	// Let mounted layouts' useQuery surface errors; do not fail route setup.
}

function userProfileLink(username: string) {
	return `/user/${encodeURIComponent(username)}`
}
</script>

<template>
	<div class="m3-hosting-access-page">
		<ServersManageAccessPage :user-profile-link="userProfileLink" />
	</div>
</template>

<style scoped>
html.app-frosted:not(.retro-mode) .m3-hosting-access-page :deep(.bg-surface-2) {
	background-color: var(--md-sys-color-surface-container);
	border-color: var(--md-sys-color-outline-variant);
}

html.app-frosted:not(.retro-mode) .m3-hosting-access-page :deep(.bg-surface-3) {
	background-color: var(--md-sys-color-surface-container-high);
	border-color: var(--md-sys-color-outline-variant);
}

html.app-frosted:not(.retro-mode) .m3-hosting-access-page :deep(.bg-surface-4) {
	background-color: var(--md-sys-color-surface-container-highest);
	border-color: var(--md-sys-color-outline-variant);
}
</style>
