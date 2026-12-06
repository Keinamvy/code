<script setup lang="ts">
import {
	injectModrinthClient,
	injectModrinthServerContext,
	ServersManageFilesPage,
} from '@modrinth/ui'
import { useQueryClient } from '@tanstack/vue-query'

const client = injectModrinthClient()
const { serverId } = injectModrinthServerContext()
const queryClient = useQueryClient()

try {
	await queryClient.ensureQueryData({
		queryKey: ['files', serverId, '/'],
		queryFn: () => client.kyros.files_v0.listDirectory('/', 1, 2000),
		staleTime: 30_000,
	})
} catch {
	// Let mounted layouts' useQuery surface errors; do not fail route setup.
}
</script>

<template>
	<div class="m3-hosting-files-page">
		<ServersManageFilesPage />
	</div>
</template>

<style scoped>
html.app-frosted:not(.retro-mode) .m3-hosting-files-page :deep(.sticky.top-0.bg-surface-3) {
	background-color: var(--glass-surface-chrome);
	border-bottom: 1px solid var(--glass-border);
	backdrop-filter: blur(var(--glass-blur)) saturate(1.2);
	-webkit-backdrop-filter: blur(var(--glass-blur)) saturate(1.2);
}

html.app-frosted.app-frosted-opaque:not(.retro-mode)
	.m3-hosting-files-page
	:deep(.sticky.top-0.bg-surface-3) {
	background-color: var(--md-sys-color-surface-container-low);
	backdrop-filter: none;
	-webkit-backdrop-filter: none;
}

@media (prefers-reduced-transparency: reduce) {
	html.app-frosted:not(.retro-mode) .m3-hosting-files-page :deep(.sticky.top-0.bg-surface-3) {
		background-color: var(--md-sys-color-surface-container-low);
		backdrop-filter: none;
		-webkit-backdrop-filter: none;
	}
}

html.app-frosted:not(.retro-mode) .m3-hosting-files-page :deep(.rounded-\[20px\].border-surface-4) {
	background-color: var(--md-sys-color-surface-container);
	border-color: var(--md-sys-color-outline-variant);
	border-radius: var(--md-sys-shape-corner-large-increased, 1.25rem);
}
</style>
