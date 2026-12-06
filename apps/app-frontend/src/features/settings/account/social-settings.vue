<template>
	<div class="m3-account-social-settings">
		<AccountSocialSettings
			:get-blocked-users="get_blocked_users"
			:get-users="getUsers"
			:unblock-user="unblock_user"
		/>
	</div>
</template>

<script setup lang="ts">
import type { Labrinth } from '@modrinth/api-client'
import { AccountSocialSettings, injectModrinthClient } from '@modrinth/ui'

import { get_blocked_users, unblock_user } from '@/helpers/users'

const client = injectModrinthClient()

function getUsers(userIds: string[]): Promise<Labrinth.Users.v2.User[]> {
	return client.labrinth.users_v2.getMultiple(userIds)
}
</script>

<style scoped>
html.app-frosted:not(.retro-mode) .m3-account-social-settings :deep(.from-surface-2),
html.app-frosted:not(.retro-mode) .m3-account-social-settings :deep(.from-bg-raised) {
	--tw-gradient-from: var(--md-sys-color-surface-container-low) var(--tw-gradient-from-position);
}

html.app-frosted:not(.retro-mode) .m3-account-social-settings :deep(.border-surface-4) {
	border-color: var(--md-sys-color-outline-variant);
	border-radius: var(--md-sys-shape-corner-large, 1rem);
}
</style>
