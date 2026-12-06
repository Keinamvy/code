<template>
	<div class="m3-members-table">
		<InvitedPlayersTable
			:rows="rows"
			:can-manage="!actionsLocked"
			:push-update-disabled="pushUpdateDisabled"
			:push-update-pending="pushUpdatePending"
			:invite-label="formatMessage(messages.inviteFriends)"
			:invite-disabled="inviteDisabled"
			:invite-pending="invitePending"
			@push-update="management.pushUpdate($event)"
			@invite="management.invite($event)"
			@remove="management.remove"
		/>
	</div>
</template>

<script setup lang="ts">
import { defineMessages, InvitedPlayersTable, useVIntl } from '@modrinth/ui'

import { injectSharedInstanceManagement } from './shared-instance-management-context'

const management = injectSharedInstanceManagement()
const { formatMessage } = useVIntl()
const messages = defineMessages({
	inviteFriends: { id: 'app.instance.share.invite-friends', defaultMessage: 'Invite friends' },
})
const {
	rows,
	actionsLocked,
	inviteDisabled,
	invitePending,
	pushUpdateDisabled,
	pushUpdatePending,
} = management
</script>

<style scoped lang="scss">
html.app-frosted:not(.retro-mode) .m3-members-table {
	:deep(> div > div:first-child) {
		padding: 0.75rem;
		border-radius: var(--md-sys-shape-corner-large, 1rem);
		background-color: var(--glass-surface-chrome);
		border: 1px solid var(--glass-border);
		box-shadow: var(--glass-specular);
		backdrop-filter: blur(var(--glass-blur)) saturate(1.25);
		-webkit-backdrop-filter: blur(var(--glass-blur)) saturate(1.25);
	}

	:deep(.m3-table-wrapper) {
		background-color: var(--md-sys-color-surface-container);
		border-color: var(--md-sys-color-outline-variant);
		border-radius: var(--md-sys-shape-corner-large-increased, 1.25rem);
		box-shadow: var(--shadow-card);
		backdrop-filter: none;
		-webkit-backdrop-filter: none;
	}

	:deep(.sm\:hidden > div) {
		background-color: var(--md-sys-color-surface-container);
		border-color: var(--md-sys-color-outline-variant);
		border-radius: var(--md-sys-shape-corner-large, 1rem);
		box-shadow: var(--shadow-card);
	}

	:deep(span.rounded-full.bg-surface-4) {
		background-color: var(--md-sys-color-secondary-container);
		border-color: transparent;
		color: var(--md-sys-color-on-secondary-container);
	}

	:deep(button[aria-pressed]) {
		border-radius: var(--md-sys-shape-corner-full, 9999px);
		transition:
			background-color 150ms cubic-bezier(0.2, 0, 0, 1),
			border-color 150ms cubic-bezier(0.2, 0, 0, 1);

		&[aria-pressed='true'] {
			background-color: var(--md-sys-color-primary-container);
			border-color: transparent;
			color: var(--md-sys-color-on-primary-container);
		}

		&[aria-pressed='false'] {
			background-color: var(--md-sys-color-surface-container-high);
			border-color: var(--md-sys-color-outline-variant);
			color: var(--md-sys-color-on-surface-variant);
		}
	}
}

html.app-frosted.app-frosted-opaque:not(.retro-mode) .m3-members-table {
	:deep(> div > div:first-child) {
		background-color: var(--md-sys-color-surface-container-low);
		backdrop-filter: none;
		-webkit-backdrop-filter: none;
	}
}

@media (prefers-reduced-transparency: reduce) {
	html.app-frosted:not(.retro-mode) .m3-members-table {
		:deep(> div > div:first-child) {
			background-color: var(--md-sys-color-surface-container-low);
			backdrop-filter: none;
			-webkit-backdrop-filter: none;
		}
	}
}

@media (prefers-reduced-motion: reduce) {
	html.app-frosted:not(.retro-mode) .m3-members-table {
		:deep(button[aria-pressed]) {
			transition: none !important;
		}

		:deep(.animate-spin) {
			animation: none !important;
		}
	}
}
</style>
