<script setup lang="ts">
import { defineMessages, provideSharingSettings, SharingSettingsLayout } from '@modrinth/ui'

import { config } from '@/config'

import { useInstanceSharingSettings } from './use-sharing-settings'

provideSharingSettings(useInstanceSharingSettings())

const messages = defineMessages({
	unpublishDescription: {
		id: 'installation-settings.shared-instance.unpublish-description',
		defaultMessage:
			'Remove this shared instance from Modrinth and stop sending updates to anyone using it. Your local instance will not be affected.',
	},
	unpublishConfirmation: {
		id: 'installation-settings.unpublish-shared-instance.modal.admonition-body',
		defaultMessage:
			"This deletes the shared instance from Modrinth's servers. People using it in the Modrinth App will stop receiving updates, but your local instance and its content will stay on this device.",
	},
})
</script>

<template>
	<div class="m3-sharing-settings">
		<SharingSettingsLayout
			:site-url="config.siteUrl"
			is-app
			:unpublish-description="messages.unpublishDescription"
			:unpublish-confirmation="messages.unpublishConfirmation"
		/>
	</div>
</template>

<style scoped lang="scss">
html.app-frosted:not(.retro-mode) .m3-sharing-settings {
	:deep(.sm\:hidden > div) {
		background-color: var(--md-sys-color-surface-container);
		border-color: var(--md-sys-color-outline-variant);
		border-radius: var(--md-sys-shape-corner-large, 1rem);
	}
}

@media (prefers-reduced-motion: reduce) {
	html.app-frosted:not(.retro-mode) .m3-sharing-settings {
		:deep(.animate-spin) {
			animation: none !important;
		}
	}
}
</style>
