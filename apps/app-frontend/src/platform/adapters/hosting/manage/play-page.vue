<script setup lang="ts">
import {
	injectFileDownload,
	injectModrinthServerContext,
	injectServerPlay,
	ServersManagePlayPage,
} from '@modrinth/ui'

import { config } from '@/config'

const { play } = injectServerPlay()
const fileDownload = injectFileDownload()
const { serverId, server } = injectModrinthServerContext()
async function downloadMrpack(instanceId: string, version: number, filename: string) {
	await fileDownload.download({
		type: 'mrpack',
		instanceId,
		version,
		filename,
		serverId,
		serverName: server.value.name,
	})
}
</script>

<template>
	<div class="m3-hosting-play-page">
		<ServersManagePlayPage
			:on-play-server="play"
			:on-download-mrpack="downloadMrpack"
			:site-url="config.siteUrl"
		/>
	</div>
</template>

<style scoped>
html.app-frosted:not(.retro-mode) .m3-hosting-play-page :deep(.rounded-\[20px\].bg-surface-3) {
	background-color: var(--md-sys-color-surface-container);
	border-color: var(--md-sys-color-outline-variant);
	border-radius: var(--md-sys-shape-corner-large-increased, 1.25rem);
	box-shadow: var(--shadow-card);
}
</style>
