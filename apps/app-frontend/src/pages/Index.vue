<script setup lang="ts">
import { PlayIcon, PlusIcon } from '@modrinth/assets'
import {
	ContextMenu,
	defineMessages,
	injectAuth,
	injectModrinthClient,
	injectNotificationManager,
	useVIntl,
} from '@modrinth/ui'
import { useQuery, useQueryClient } from '@tanstack/vue-query'
import dayjs from 'dayjs'
import { computed, inject, ref, watch } from 'vue'
import { onBeforeRouteLeave } from 'vue-router'

import LibrarySection from '@/components/ui/library/index.vue'
import { libraryScrollTop } from '@/components/ui/library/view-state'
import WelcomeScreen from '@/components/ui/WelcomeScreen.vue'
import RecentWorldsList from '@/components/ui/world/RecentWorldsList.vue'
import { useAppSettings } from '@/composables/use-app-settings.ts'
import { useHiddenInstances } from '@/features/library/hidden-instances/use-hidden-instances'
import { prefetchSharedInstanceLibrary } from '@/features/library/shared-instances/queries'
import { traceStartupStep } from '@/helpers/startup-debug'
import { instanceListQueryOptions } from '@/pages/instance/query-options'
import { skipCreateInstanceOnboarding } from '@/platform/app-lib/onboarding-checklist/commands'
import { injectOnboardingChecklist } from '@/providers/onboarding-checklist'
import { useRootBreadcrumb } from '@/shared/breadcrumbs'

defineOptions({
	name: 'LibraryPage',
})

const { formatMessage } = useVIntl()
const { handleError } = injectNotificationManager()
const { hasCreatedInstance, isReady } = injectOnboardingChecklist()
const showCreationModal = inject<() => void>('showCreationModal')
const pageOptions = ref<InstanceType<typeof ContextMenu>>()
const appSettings = useAppSettings()
const { hiddenIds: hiddenInstanceIds } = useHiddenInstances()
const auth = injectAuth()
const modrinthClient = injectModrinthClient()
const queryClient = useQueryClient()
onBeforeRouteLeave(() => {
	libraryScrollTop.value = document.querySelector('.app-viewport')?.scrollTop ?? 0
})

const messages = defineMessages({
	home: {
		id: 'app.navigation.home',
		defaultMessage: 'Home',
	},
	newInstance: {
		id: 'app.library.context-menu.create-instance',
		defaultMessage: 'New instance',
	},
	libraryActionsLabel: {
		id: 'app.library.actions.label',
		defaultMessage: 'Library actions',
	},
})

useRootBreadcrumb({
	slot: 'root',
	id: 'home',
	label: formatMessage(messages.home),
	to: '/',
	visual: { type: 'icon', component: PlayIcon },
})

watch(
	() => (isReady.value && !hasCreatedInstance.value ? auth.user.value?.id : null),
	(userId) => {
		if (!userId) return
		prefetchSharedInstanceLibrary(queryClient, modrinthClient, userId).catch((error) =>
			console.warn('Failed to prefetch shared instance library:', error),
		)
	},
	{ immediate: true },
)

function skipWelcomeScreen() {
	skipCreateInstanceOnboarding().catch(handleError)
}

const instancesQuery = useQuery(instanceListQueryOptions())
const instances = computed(() => instancesQuery.data.value ?? [])
if (hasCreatedInstance.value) {
	await traceStartupStep('Load library instances', () => instancesQuery.suspense()).catch(
		handleError,
	)
}

const recentInstances = computed(() =>
	instances.value
		.filter((instance) => !instance.launch_blocked && !hiddenInstanceIds.value.has(instance.id))
		.sort((a, b) => dayjs(b.last_played ?? b.created).diff(dayjs(a.last_played ?? a.created))),
)

function openPageContextMenu(event: MouseEvent) {
	if (
		!(event.target instanceof HTMLElement) ||
		!event.target.hasAttribute('data-library-page-background')
	) {
		return
	}

	event.preventDefault()
	event.stopPropagation()
	pageOptions.value?.open(event, [
		{
			id: 'new_instance',
			label: formatMessage(messages.newInstance),
			icon: PlusIcon,
			action: () => showCreationModal?.(),
		},
	])
}
</script>

<template>
	<WelcomeScreen v-if="isReady && !hasCreatedInstance" @skip="skipWelcomeScreen" />
	<div
		v-else-if="isReady"
		data-library-page-background
		class="m3-home-page flex flex-col gap-3 p-6"
		@contextmenu="openPageContextMenu"
	>
		<RecentWorldsList
			v-if="recentInstances?.length > 0 && appSettings.showJumpIn"
			class="m3-jump-in-callout"
			:recent-instances="recentInstances"
		/>
		<LibrarySection :instances="instances" />
		<ContextMenu ref="pageOptions" :label="formatMessage(messages.libraryActionsLabel)" />
	</div>
</template>

<style scoped>
html.app-frosted:not(.retro-mode) .m3-home-page {
	gap: 1.5rem;
}

html.app-frosted:not(.retro-mode) .m3-jump-in-callout {
	padding: 1.125rem 1.25rem;
	border-radius: var(--md-sys-shape-corner-extra-large, 1.75rem);
	background-color: var(--glass-surface-card-low);
	border: 1px solid var(--glass-border);
	box-shadow: var(--glass-specular), var(--shadow-card);
	backdrop-filter: blur(var(--glass-card-blur)) saturate(1.25);
	-webkit-backdrop-filter: blur(var(--glass-card-blur)) saturate(1.25);
}

html.app-frosted:not(.retro-mode) .m3-jump-in-callout :deep(button.group) {
	margin-top: 0;
	margin-bottom: 0.875rem;
	margin-left: -0.5rem;
	padding: 0.25rem 0.625rem 0.25rem 0.5rem;
	border-radius: var(--md-sys-shape-corner-full, 9999px);
	transition: background-color var(--md-sys-motion-duration-fast, 150ms)
		var(--md-sys-motion-easing-standard, cubic-bezier(0.2, 0, 0, 1));
}

html.app-frosted:not(.retro-mode) .m3-jump-in-callout :deep(button.group:hover) {
	background-color: color-mix(in srgb, var(--md-sys-color-on-surface) 8%, transparent);
}

html.app-frosted:not(.retro-mode) .m3-jump-in-callout :deep(button.group:focus-visible) {
	outline: 2px solid var(--md-sys-color-primary);
	outline-offset: 2px;
}

html.app-frosted:not(.retro-mode) .m3-jump-in-callout :deep(button.group > span),
html.app-frosted:not(.retro-mode) .m3-home-page :deep(section[data-library-page-background] > h2) {
	display: inline-flex;
	align-items: center;
	gap: 0.625rem;
	letter-spacing: -0.015em;
	color: var(--md-sys-color-on-surface);
}

html.app-frosted:not(.retro-mode) .m3-jump-in-callout :deep(button.group > span::before),
html.app-frosted:not(.retro-mode)
	.m3-home-page
	:deep(section[data-library-page-background] > h2::before) {
	content: '';
	width: 0.25rem;
	height: 1.25rem;
	border-radius: var(--md-sys-shape-corner-full, 9999px);
	background-color: var(--md-sys-color-primary);
	flex-shrink: 0;
}

html.app-frosted:not(.retro-mode) .m3-home-page :deep(section[data-library-page-background]) {
	gap: 1rem;
}

html.app-frosted:not(.retro-mode) .m3-jump-in-callout :deep(.clickable-card) {
	background-color: var(--glass-surface-card);
	border-color: var(--glass-border);
	border-radius: var(--md-sys-shape-corner-large-increased, 1.25rem);
	box-shadow: var(--glass-specular), var(--shadow-card);
	filter: none;
	backdrop-filter: blur(var(--glass-card-blur)) saturate(1.25);
	-webkit-backdrop-filter: blur(var(--glass-card-blur)) saturate(1.25);
	transition:
		background-color 180ms cubic-bezier(0.2, 0, 0, 1),
		border-color 180ms cubic-bezier(0.2, 0, 0, 1);
}

html.app-frosted:not(.retro-mode) .m3-jump-in-callout :deep(.clickable-card.border-dashed) {
	background-color: var(--glass-surface-card-low);
}

html.app-frosted:not(.retro-mode)
	.m3-jump-in-callout
	:deep(
		.smart-clickable--has-clickable
			> :first-child:hover
			+ .smart-clickable__contents
			.clickable-card
	),
html.app-frosted:not(.retro-mode)
	.m3-jump-in-callout
	:deep(
		.smart-clickable--has-clickable
			> :first-child:focus-visible
			+ .smart-clickable__contents
			.clickable-card
	),
html.app-frosted:not(.retro-mode)
	.m3-jump-in-callout
	:deep(.smart-clickable--has-clickable .smart-clickable__contents:hover .clickable-card),
html.app-frosted:not(.retro-mode) .m3-jump-in-callout :deep(.clickable-card:hover) {
	background-color: var(--glass-surface-card-hover);
	border-color: var(--md-sys-color-outline);
	filter: none;
}

html.app-frosted.app-frosted-opaque:not(.retro-mode) .m3-jump-in-callout {
	background-color: var(--md-sys-color-surface-container-low);
	border-color: var(--md-sys-color-outline-variant);
	backdrop-filter: none;
	-webkit-backdrop-filter: none;
}

html.app-frosted.app-frosted-opaque:not(.retro-mode) .m3-jump-in-callout :deep(.clickable-card) {
	background-color: var(--md-sys-color-surface-container);
	border-color: var(--md-sys-color-outline-variant);
	backdrop-filter: none;
	-webkit-backdrop-filter: none;
}

html.app-frosted.app-frosted-opaque:not(.retro-mode)
	.m3-jump-in-callout
	:deep(.clickable-card.border-dashed) {
	background-color: var(--md-sys-color-surface-container-low);
}

html.app-frosted.app-frosted-opaque:not(.retro-mode)
	.m3-jump-in-callout
	:deep(
		.smart-clickable--has-clickable
			> :first-child:hover
			+ .smart-clickable__contents
			.clickable-card
	),
html.app-frosted.app-frosted-opaque:not(.retro-mode)
	.m3-jump-in-callout
	:deep(
		.smart-clickable--has-clickable
			> :first-child:focus-visible
			+ .smart-clickable__contents
			.clickable-card
	),
html.app-frosted.app-frosted-opaque:not(.retro-mode)
	.m3-jump-in-callout
	:deep(.smart-clickable--has-clickable .smart-clickable__contents:hover .clickable-card),
html.app-frosted.app-frosted-opaque:not(.retro-mode)
	.m3-jump-in-callout
	:deep(.clickable-card:hover) {
	background-color: var(--md-sys-color-surface-container-high);
}

@media (prefers-reduced-transparency: reduce) {
	html.app-frosted:not(.retro-mode) .m3-jump-in-callout {
		background-color: var(--md-sys-color-surface-container-low);
		border-color: var(--md-sys-color-outline-variant);
		backdrop-filter: none;
		-webkit-backdrop-filter: none;
	}

	html.app-frosted:not(.retro-mode) .m3-jump-in-callout :deep(.clickable-card) {
		background-color: var(--md-sys-color-surface-container);
		border-color: var(--md-sys-color-outline-variant);
		backdrop-filter: none;
		-webkit-backdrop-filter: none;
	}

	html.app-frosted:not(.retro-mode) .m3-jump-in-callout :deep(.clickable-card.border-dashed) {
		background-color: var(--md-sys-color-surface-container-low);
	}

	html.app-frosted:not(.retro-mode)
		.m3-jump-in-callout
		:deep(
			.smart-clickable--has-clickable
				> :first-child:hover
				+ .smart-clickable__contents
				.clickable-card
		),
	html.app-frosted:not(.retro-mode)
		.m3-jump-in-callout
		:deep(
			.smart-clickable--has-clickable
				> :first-child:focus-visible
				+ .smart-clickable__contents
				.clickable-card
		),
	html.app-frosted:not(.retro-mode)
		.m3-jump-in-callout
		:deep(.smart-clickable--has-clickable .smart-clickable__contents:hover .clickable-card),
	html.app-frosted:not(.retro-mode) .m3-jump-in-callout :deep(.clickable-card:hover) {
		background-color: var(--md-sys-color-surface-container-high);
	}
}

@media (prefers-reduced-motion: reduce) {
	html.app-frosted:not(.retro-mode) .m3-jump-in-callout :deep(button.group),
	html.app-frosted:not(.retro-mode) .m3-jump-in-callout :deep(.clickable-card),
	html.app-frosted:not(.retro-mode) .m3-jump-in-callout :deep(.smart-clickable__contents) {
		transition: none !important;
		transform: none !important;
	}
}
</style>
