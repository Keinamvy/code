<template>
	<div
		class="m3-hosting-manage-layout w-full pt-6"
		:class="isOverviewRoute ? 'flex min-h-full flex-col' : 'h-full'"
	>
		<ServersManageRootLayout
			:server-id="serverId"
			:layout-mode="isOverviewRoute ? 'fill' : 'page'"
			:reload-page="() => router.go(0)"
			:resolve-viewer="resolveViewer"
			:show-copy-id-action="appSettings.devMode"
			:site-url="config.siteUrl"
			:auth-user="authUser"
			:navigate-to-billing="() => openUrl('https://modrinth.com/settings/billing')"
			:navigate-to-admin-billing="
				(ownerId: string) => openUrl(`https://modrinth.com/admin/billing/${ownerId}`)
			"
			:navigate-to-servers="() => router.push('/hosting/manage')"
			:browse-modpacks="
				({ serverId: sid, worldId: wid, from }) => {
					router.push({
						path: '/browse/modpack',
						query: { sid, wid: wid ?? undefined, from },
					})
				}
			"
			:browse-content="
				({ serverId: sid, worldId: wid, type }) => {
					router.push({
						path: `/browse/${type}`,
						query: { sid, wid: wid ?? undefined },
					})
				}
			"
		>
			<template #default>
				<RouterView v-slot="{ Component }">
					<template v-if="Component">
						<Suspense>
							<component :is="Component" />
						</Suspense>
					</template>
				</RouterView>
			</template>
		</ServersManageRootLayout>
	</div>
</template>

<script setup lang="ts">
import type { Archon, Labrinth } from '@modrinth/api-client'
import { ServerStackIcon } from '@modrinth/assets'
import {
	commonMessages,
	injectAuth,
	injectModrinthClient,
	ServersManageRootLayout,
	useVIntl,
} from '@modrinth/ui'
import { useQuery, useQueryClient } from '@tanstack/vue-query'
import { openUrl } from '@tauri-apps/plugin-opener'
import { computed, ref, shallowRef, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'

import { useAppSettings } from '@/composables/use-app-settings.ts'
import { config } from '@/config'
import { get_user } from '@/helpers/cache'
import { get as getCreds } from '@/helpers/mr_auth'
import { provideBreadcrumbParent, useBreadcrumb, useRootBreadcrumb } from '@/shared/breadcrumbs'
import { useCachedServerIcon } from '@/shared/composables/use-cached-server-icon'

const route = useRoute()
const router = useRouter()
const auth = injectAuth()
const client = injectModrinthClient()
const queryClient = useQueryClient()
const appSettings = useAppSettings()
const { formatMessage } = useVIntl()

const serverRoute = shallowRef(router.currentRoute.value)
watch(
	router.currentRoute,
	(nextRoute) => {
		if (nextRoute.matched.some((record) => record.name === 'ServerManage')) {
			serverRoute.value = nextRoute
		}
	},
	{ flush: 'sync' },
)

const isOverviewRoute = computed(() => serverRoute.value.name === 'ServerManageOverview')

const serverId = computed(() => {
	const rawId = serverRoute.value.params.id
	return Array.isArray(rawId) ? (rawId[0] ?? '') : (rawId ?? '')
})

function getCachedServerName(id: string): string | undefined {
	return queryClient
		.getQueryData<Archon.Servers.v0.ServerGetResponse>(['servers'])
		?.servers.find((server) => server.server_id === id)?.name
}

const { data: serverData } = useQuery({
	queryKey: computed(() => ['servers', 'detail', serverId.value]),
	queryFn: () => client.archon.servers_v0.get(serverId.value),
	enabled: computed(() => Boolean(serverId.value)),
	placeholderData: () =>
		queryClient
			.getQueryData<Archon.Servers.v0.ServerGetResponse>(['servers'])
			?.servers.find((server) => server.server_id === serverId.value),
	staleTime: 30_000,
})

const breadcrumbServerId = ref(serverId.value)
const breadcrumbLabel = ref(
	getCachedServerName(serverId.value) ?? formatMessage(commonMessages.loadingLabel),
)
watch(
	serverId,
	(value) => {
		if (!route.path.startsWith('/hosting/manage/') || route.name === 'Servers') return
		breadcrumbServerId.value = value
		breadcrumbLabel.value = getCachedServerName(value) ?? formatMessage(commonMessages.loadingLabel)
	},
	{ flush: 'sync' },
)
watch(
	serverData,
	(server) => {
		if (!route.path.startsWith('/hosting/manage/') || !server?.name) return
		breadcrumbLabel.value = server.name
	},
	{ immediate: true },
)

const serverIcon = useCachedServerIcon(breadcrumbServerId)
const hostingBreadcrumb = useRootBreadcrumb({
	slot: 'root',
	id: 'servers',
	label: 'Hosting',
	to: '/hosting/manage/',
	visual: { type: 'icon', component: ServerStackIcon },
})
const serverBreadcrumb = useBreadcrumb(
	{
		slot: 'server',
		id: () => `server:${breadcrumbServerId.value}`,
		label: breadcrumbLabel,
		visual: () => ({
			type: 'image',
			src: serverIcon.value,
			alt: breadcrumbLabel.value,
		}),
		to: () => `/hosting/manage/${encodeURIComponent(breadcrumbServerId.value)}`,
	},
	{ parent: hostingBreadcrumb },
)
provideBreadcrumbParent(serverBreadcrumb)

watch(
	() => auth.user.value,
	(user, previousUser) => {
		if (user || !previousUser) return
		if (route.path === '/hosting/manage' || route.path === '/hosting/manage/') return
		void router.replace('/hosting/manage')
	},
)

const authUser = computed(() => {
	const user = auth.user.value
	if (!user?.id) return undefined
	return {
		id: user.id,
		username: user.username,
		email: user.email ?? '',
		created: user.created,
	}
})

async function resolveViewer(): Promise<{ userId: string | null; userRole: string | null }> {
	const credentials = await getCreds().catch(() => null)
	if (!credentials?.user_id) {
		return { userId: null, userRole: null }
	}

	const user = await get_user(credentials.user_id, 'bypass').catch(() => null)
	const typedUser = user as Labrinth.Users.v2.User | null
	return {
		userId: credentials.user_id,
		userRole: typedUser?.role ?? null,
	}
}
</script>

<style scoped>
html.app-frosted:not(.retro-mode)
	.m3-hosting-manage-layout
	:deep([data-pyro-server-manager-root] > .server-stagger-item:first-child:has(.border-divider)) {
	padding: 1.25rem;
	border-radius: var(--md-sys-shape-corner-extra-large, 1.75rem);
	background-color: var(--glass-surface-overlay);
	border: 1px solid var(--glass-border);
	box-shadow: var(--glass-specular), var(--shadow-card);
	backdrop-filter: blur(calc(var(--glass-blur) * 0.85)) saturate(1.2);
	-webkit-backdrop-filter: blur(calc(var(--glass-blur) * 0.85)) saturate(1.2);
}

html.app-frosted:not(.retro-mode)
	.m3-hosting-manage-layout
	:deep(
		[data-pyro-server-manager-root]
			> .server-stagger-item:first-child:has(.border-divider)
			> .border-divider
	) {
	border-bottom: 0;
	padding-bottom: 0;
}

html.app-frosted.app-frosted-opaque:not(.retro-mode)
	.m3-hosting-manage-layout
	:deep([data-pyro-server-manager-root] > .server-stagger-item:first-child:has(.border-divider)) {
	background-color: var(--md-sys-color-surface-container-low);
	backdrop-filter: none;
	-webkit-backdrop-filter: none;
}

@media (prefers-reduced-transparency: reduce) {
	html.app-frosted:not(.retro-mode)
		.m3-hosting-manage-layout
		:deep([data-pyro-server-manager-root] > .server-stagger-item:first-child:has(.border-divider)) {
		background-color: var(--md-sys-color-surface-container-low);
		backdrop-filter: none;
		-webkit-backdrop-filter: none;
	}
}

html.app-frosted:not(.retro-mode) .m3-hosting-manage-layout :deep(pre.markdown-body) {
	background-color: var(--md-sys-color-surface-container);
	border: 1px solid var(--md-sys-color-outline-variant);
	border-radius: var(--md-sys-shape-corner-large, 1rem);
}
</style>
