<script setup lang="ts">
import { ServersManageOverviewPage } from '@modrinth/ui'
</script>

<template>
	<ServersManageOverviewPage class="m3-hosting-overview-page" fill-console />
</template>

<style scoped>
html.app-frosted:not(.retro-mode) .m3-hosting-overview-page :deep(.rounded-\[20px\].bg-surface-3) {
	background-color: var(--md-sys-color-surface-container);
	border-color: var(--md-sys-color-outline-variant);
	border-radius: var(--md-sys-shape-corner-large-increased, 1.25rem);
	box-shadow: var(--shadow-card);
}

html.app-frosted:not(.retro-mode) .m3-hosting-overview-page :deep(button.self-start.bg-surface-3) {
	background-color: var(--md-sys-color-surface-container-high);
	border: 1px solid var(--md-sys-color-outline-variant);
	border-radius: var(--md-sys-shape-corner-full, 9999px);
}

html.app-frosted:not(.retro-mode)
	.m3-hosting-overview-page
	:deep(button.self-start.bg-surface-3:hover) {
	background-color: var(--md-sys-color-surface-container-highest);
	filter: none;
}
</style>
