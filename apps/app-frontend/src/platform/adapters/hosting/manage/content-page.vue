<script setup lang="ts">
import {
	injectModrinthClient,
	injectModrinthServerContext,
	ServersManageContentPage,
} from '@modrinth/ui'
import { useQueryClient } from '@tanstack/vue-query'

const client = injectModrinthClient()
const { serverId, worldId } = injectModrinthServerContext()
const queryClient = useQueryClient()

if (worldId.value) {
	try {
		await queryClient.ensureQueryData({
			queryKey: ['content', 'list', 'v1', serverId],
			queryFn: () =>
				client.archon.content_v1.getAddons(serverId, worldId.value!, { from_modpack: false }),
			staleTime: 30_000,
		})
	} catch {
		// Let mounted layouts' useQuery surface errors; do not fail route setup.
	}
}
</script>

<template>
	<div class="m3-hosting-content-page">
		<ServersManageContentPage />
	</div>
</template>

<style scoped>
html.app-frosted:not(.retro-mode) .m3-hosting-content-page :deep(.sticky.top-0.bg-surface-3) {
	background-color: var(--glass-surface-chrome);
	border: 1px solid var(--glass-border);
	border-radius: var(--md-sys-shape-corner-large, 1rem);
	box-shadow: var(--glass-specular);
	backdrop-filter: blur(var(--glass-blur)) saturate(1.2);
	-webkit-backdrop-filter: blur(var(--glass-blur)) saturate(1.2);
}

html.app-frosted.app-frosted-opaque:not(.retro-mode)
	.m3-hosting-content-page
	:deep(.sticky.top-0.bg-surface-3) {
	background-color: var(--md-sys-color-surface-container-low);
	backdrop-filter: none;
	-webkit-backdrop-filter: none;
}

@media (prefers-reduced-transparency: reduce) {
	html.app-frosted:not(.retro-mode) .m3-hosting-content-page :deep(.sticky.top-0.bg-surface-3) {
		background-color: var(--md-sys-color-surface-container-low);
		backdrop-filter: none;
		-webkit-backdrop-filter: none;
	}
}
</style>
