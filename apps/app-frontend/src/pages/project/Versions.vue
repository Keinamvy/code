<template>
	<div class="m3-project-versions">
		<ProjectPageVersions
			:loaders="loaderTags"
			:game-versions="gameVersionTags"
			:versions="versions"
			:project="project"
			:show-environment-column="appSettings.featureFlags.show_version_environment_column"
			:version-link="(version) => buildProjectHref(`/project/${project.id}/version/${version.id}`)"
		>
			<template #actions="{ version }">
				<IconButton
					v-if="serverInstallContext"
					v-tooltip="
						serverSelectedVersionId === version.id
							? formatMessage(commonMessages.selectedLabel)
							: formatMessage(commonMessages.installButton)
					"
					type="quiet"
					color="green"
					:label="
						serverSelectedVersionId === version.id
							? formatMessage(commonMessages.selectedLabel)
							: formatMessage(commonMessages.installButton)
					"
					:disabled="
						installing ||
						serverInstalled ||
						(!!serverSelectedVersionId && serverSelectedVersionId !== version.id)
					"
					@click.stop="() => install(version.id)"
				>
					<CheckIcon v-if="serverSelectedVersionId === version.id" />
					<DownloadIcon v-else />
				</IconButton>
				<IconButton
					v-else
					v-tooltip="
						!installed
							? formatMessage(commonMessages.installButton)
							: version.id !== installedVersion
								? formatMessage(commonMessages.switchToVersionButton)
								: formatMessage(messages.alreadyInstalled)
					"
					type="quiet"
					:color="installed && version.id === installedVersion ? undefined : 'green'"
					:label="
						!installed
							? formatMessage(commonMessages.installButton)
							: version.id !== installedVersion
								? formatMessage(commonMessages.switchToVersionButton)
								: formatMessage(messages.alreadyInstalled)
					"
					:disabled="installing || (installed && version.id === installedVersion)"
					@click.stop="() => install(version.id)"
				>
					<DownloadIcon v-if="!installed" />
					<SwapIcon v-else-if="installed && version.id !== installedVersion" />
					<CheckIcon v-else />
				</IconButton>
				<ButtonLink
					v-tooltip="formatMessage(commonMessages.openInBrowserButton)"
					type="quiet"
					:href="`https://modrinth.com/${project.project_type}/${project.slug}/version/${version.id}`"
					target="_blank"
					class="!w-9 !px-0 !rounded-full"
				>
					<ExternalIcon />
				</ButtonLink>
			</template>
		</ProjectPageVersions>
	</div>
</template>

<script setup>
import { CheckIcon, DownloadIcon, ExternalIcon } from '@modrinth/assets'
import {
	ButtonLink,
	commonMessages,
	defineMessages,
	IconButton,
	ProjectPageVersions,
	useVIntl,
} from '@modrinth/ui'
import { useRoute } from 'vue-router'

import { SwapIcon } from '@/assets/icons/index.js'
import { useAppSettings } from '@/composables/use-app-settings.ts'

const { formatMessage } = useVIntl()
const appSettings = useAppSettings()

const messages = defineMessages({
	alreadyInstalled: {
		id: 'app.project.versions.already-installed',
		defaultMessage: 'Already installed',
	},
})

defineProps({
	project: {
		type: Object,
		default: () => {},
	},
	versions: {
		type: Array,
		required: true,
	},
	install: {
		type: Function,
		required: true,
	},
	installed: {
		type: Boolean,
		default: null,
	},
	installing: {
		type: Boolean,
		default: false,
	},
	instance: {
		type: Object,
		default: null,
	},
	installedVersion: {
		type: String,
		default: null,
	},
	serverInstallContext: {
		type: Boolean,
		default: false,
	},
	serverInstalled: {
		type: Boolean,
		default: false,
	},
	serverSelectedVersionId: {
		type: String,
		default: null,
	},
	loaderTags: {
		type: Array,
		required: true,
	},
	gameVersionTags: {
		type: Array,
		required: true,
	},
})

const route = useRoute()

function buildProjectHref(path) {
	const params = new URLSearchParams()
	for (const [key, val] of Object.entries(route.query)) {
		if (Array.isArray(val)) {
			for (const v of val) params.append(key, v)
		} else if (val) {
			params.append(key, String(val))
		}
	}
	const qs = params.toString()
	return qs ? `${path}?${qs}` : path
}
</script>

<style scoped lang="scss">
.filter-header {
	display: flex;
	flex-wrap: wrap;
	justify-content: space-between;
	align-items: center;
	gap: 0.5rem;
	margin-bottom: 0.5rem;
}

.table-row {
	grid-template-columns: min-content 1fr 1fr 1.5fr;
}

.manage {
	display: flex;
	gap: 0.5rem;
	flex-grow: 1;
}

.card-row {
	display: flex;
	align-items: center;
	justify-content: space-between;
	background-color: var(--color-raised-bg);
}

.mod-card {
	display: flex;
	flex-direction: column;
	gap: 1rem;
	overflow: hidden;
	margin-top: 0.5rem;
}

.text-combo {
	display: flex;
	align-items: center;
	gap: 0.5rem;
}

.select {
	width: 100% !important;
	max-width: 20rem;
}

.version-link {
	display: flex;
	flex-direction: column;
	gap: 0.25rem;
	text-wrap: wrap;

	.version-badge {
		display: flex;
		flex-wrap: wrap;

		.channel-indicator {
			margin-right: 0.5rem;
		}
	}
}

.stacked-text {
	display: flex;
	flex-direction: column;
	gap: 0.25rem;
	align-items: flex-start;
}

.download-cell {
	width: 4rem;
	padding: 1rem;
}

.filter-checkbox {
	:deep(.checkbox) {
		border: none;
	}
}

html.app-frosted:not(.retro-mode) .m3-project-versions {
	:deep([data-button][aria-haspopup='listbox']) {
		border-radius: var(--md-sys-shape-corner-full, 9999px) !important;
		background-color: var(--md-sys-color-surface-container-high) !important;
		border-color: var(--md-sys-color-outline-variant) !important;
		color: var(--md-sys-color-on-surface) !important;
		box-shadow: none !important;
		transition:
			background-color 150ms cubic-bezier(0.2, 0, 0, 1),
			border-color 150ms cubic-bezier(0.2, 0, 0, 1);

		&:hover,
		&:focus-visible {
			background-color: var(--md-sys-color-surface-container-highest) !important;
			border-color: var(--md-sys-color-outline) !important;
			filter: none !important;
		}
	}

	:deep([data-button][aria-haspopup='listbox'][class*='border-brand']) {
		background-color: var(--md-sys-color-primary-container) !important;
		border-color: transparent !important;
		color: var(--md-sys-color-on-primary-container) !important;

		svg {
			color: var(--md-sys-color-on-primary-container) !important;
		}
	}

	:deep(.m3-table-wrapper) {
		background-color: var(--md-sys-color-surface-container);
		border-color: var(--md-sys-color-outline-variant);
		border-radius: var(--md-sys-shape-corner-large-increased, 1.25rem);
		box-shadow: var(--shadow-card);
		backdrop-filter: none;
		-webkit-backdrop-filter: none;
	}

	:deep(.m3-table td) {
		color: var(--md-sys-color-on-surface-variant);
	}

	:deep(.version-row-name) {
		color: var(--md-sys-color-on-surface);
	}

	:deep(.version-row-link) {
		transition: background-color 150ms cubic-bezier(0.2, 0, 0, 1);
	}

	:deep(.version-row-link:hover:not(:has([data-no-row-click]:hover))),
	:deep(.version-row-link:hover:not(:has([data-no-row-click]:hover)) + .table-row-below),
	:deep(.version-row-link:has(+ .table-row-below:hover)),
	:deep(.version-row-link:has(+ .table-row-below:hover) + .table-row-below) {
		filter: none !important;
		background-color: var(--md-sys-color-surface-container-high);
	}

	:deep(.tag-list > div) {
		background-color: var(--md-sys-color-surface-container-high);
		border: 1px solid var(--md-sys-color-outline-variant);
		border-radius: var(--md-sys-shape-corner-full, 9999px);
		color: var(--md-sys-color-on-surface-variant);

		&.text-contrast {
			background-color: var(--md-sys-color-secondary-container);
			border-color: transparent;
			color: var(--md-sys-color-on-secondary-container);
		}
	}

	:deep(> .rounded-2xl.bg-bg-raised) {
		background-color: var(--md-sys-color-surface-container);
		border: 1px solid var(--md-sys-color-outline-variant);
		border-radius: var(--md-sys-shape-corner-large-increased, 1.25rem);
		box-shadow: var(--shadow-card);
	}

	:deep(> .rounded-2xl.bg-bg-raised > .bg-surface-5) {
		background-color: var(--md-sys-color-outline-variant);
	}
}

@media (prefers-reduced-motion: reduce) {
	html.app-frosted:not(.retro-mode) .m3-project-versions {
		:deep([data-button][aria-haspopup='listbox']),
		:deep(.version-row-link) {
			transition: none !important;
			transform: none !important;
		}
	}
}
</style>
