<template>
	<div class="m3-account-profile-settings">
		<AccountProfileSettings
			:patch-user="patchUser"
			:change-avatar="changeAvatar"
			:delete-avatar="deleteAvatar"
			:get-authenticated-user="getAuthenticatedUser"
			:change-username="openUsernameSettings"
			@profile-link-click="handleProfileLinkClick"
		/>
	</div>
</template>

<script setup lang="ts">
import type { Labrinth } from '@modrinth/api-client'
import { AccountProfileSettings, injectAuth, injectPageContext } from '@modrinth/ui'

import { config } from '@/config'
import { injectAppSettingsModal } from '@/features/settings/app-settings-modal/context'
import {
	change_user_avatar,
	delete_user_avatar,
	get_user_profile,
	patch_user,
} from '@/helpers/users'

const settingsModal = injectAppSettingsModal()
const auth = injectAuth()
const { openExternalUrl } = injectPageContext()

function openUsernameSettings(): void {
	openExternalUrl(`${config.siteUrl}/settings/profile`)
}

function handleProfileLinkClick(event: MouseEvent): void {
	if (!settingsModal.close()) {
		event.preventDefault()
	}
}

function patchUser(
	userId: string,
	patch: Partial<Pick<Labrinth.Users.v2.User, 'bio' | 'username'>>,
): Promise<void> {
	return patch_user(userId, patch)
}

async function changeAvatar(userId: string, file: Blob, extension: string): Promise<void> {
	await change_user_avatar(userId, new Uint8Array(await file.arrayBuffer()), extension)
}

function deleteAvatar(userId: string): Promise<void> {
	return delete_user_avatar(userId)
}

function getAuthenticatedUser(): Promise<Labrinth.Users.v3.User> {
	const userId = auth.user.value?.id
	if (!userId) throw new Error('Cannot refresh a signed-out user.')
	return get_user_profile(userId)
}
</script>

<style scoped>
html.app-frosted:not(.retro-mode) .m3-account-profile-settings :deep(.from-surface-2) {
	--tw-gradient-from: var(--md-sys-color-surface-container-low) var(--tw-gradient-from-position);
}

html.app-frosted:not(.retro-mode) .m3-account-profile-settings :deep(hr.bg-divider) {
	background-color: var(--md-sys-color-outline-variant);
}
</style>
