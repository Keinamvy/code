<template>
	<PageHeaderMetadata>
		<PageHeaderMetadataItem v-if="loadingServerPing && playersOnline !== undefined">
			<ServerOnlinePlayers :online="playersOnline" :status-online="statusOnline" hide-label />
		</PageHeaderMetadataItem>
		<PageHeaderMetadataItem
			v-if="minecraftServer?.region || loadingServerPing || hostingStatus !== undefined"
		>
			<ServerRegion v-if="minecraftServer?.region" :region="minecraftServer.region" flag-only />
			<template v-if="hostingStatus !== undefined">
				<TagItem
					class="m3-server-status-tag border !border-solid !font-medium w-max"
					:class="{
						'm3-server-status-tag--running border-green bg-highlight-green text-green':
							hostingStatus === 'running',
						'm3-server-status-tag--stopped border-red bg-highlight-red text-red':
							hostingStatus === 'stopped',
					}"
				>
					<SignalIcon />
					{{
						formatMessage(
							hostingStatus === 'running'
								? messages.online
								: hostingStatus === 'stopped'
									? messages.offline
									: messages.unknown,
						)
					}}
				</TagItem>
				<ServerPing v-if="ping !== undefined" :ping="ping" />
			</template>
			<ServerPing v-else-if="loadingServerPing" :ping="ping" :status-online="statusOnline" />
			<SpinnerIcon
				v-else
				class="size-4 animate-spin motion-reduce:animate-none"
				:aria-label="formatMessage(commonMessages.loadingLabel)"
				role="status"
			/>
		</PageHeaderMetadataItem>
		<PageHeaderMetadataItem
			v-if="showInstancePlayTime && playtimeLabel"
			:icon="TimerIcon"
			tooltip="Total playtime"
		>
			{{ playtimeLabel }}
		</PageHeaderMetadataItem>
	</PageHeaderMetadata>
</template>

<script setup lang="ts">
import type { Labrinth, SharedInstances } from '@modrinth/api-client'
import { SignalIcon, SpinnerIcon, TimerIcon } from '@modrinth/assets'
import {
	commonMessages,
	defineMessages,
	PageHeaderMetadata,
	PageHeaderMetadataItem,
	ServerOnlinePlayers,
	ServerPing,
	ServerRegion,
	TagItem,
	useVIntl,
} from '@modrinth/ui'

const { formatMessage } = useVIntl()
const messages = defineMessages({
	online: { id: 'project.server.status.online', defaultMessage: 'Online' },
	offline: { id: 'project.server.status.offline', defaultMessage: 'Offline' },
	unknown: { id: 'app.instance.server.status.unknown', defaultMessage: 'Status unknown' },
})

defineProps<{
	loadingServerPing?: boolean
	playersOnline?: number
	hostingStatus?: SharedInstances.Instances.v1.OnlineStatus
	statusOnline?: boolean
	ping?: number
	minecraftServer?: Labrinth.Projects.v3.Project['minecraft_server']
	showInstancePlayTime?: boolean
	playtimeLabel?: string
}>()
</script>

<style scoped>
html.app-frosted:not(.retro-mode) .m3-server-status-tag {
	border-radius: var(--md-sys-shape-corner-full, 9999px);
}

html.app-frosted:not(.retro-mode) .m3-server-status-tag--running {
	background-color: color-mix(
		in srgb,
		var(--color-green) 15%,
		var(--md-sys-color-surface-container-high)
	);
	border-color: color-mix(in srgb, var(--color-green) 45%, var(--md-sys-color-outline-variant));
	color: var(--color-green);
}

html.app-frosted:not(.retro-mode) .m3-server-status-tag--stopped {
	background-color: color-mix(
		in srgb,
		var(--color-red) 15%,
		var(--md-sys-color-surface-container-high)
	);
	border-color: color-mix(in srgb, var(--color-red) 45%, var(--md-sys-color-outline-variant));
	color: var(--color-red);
}
</style>
