<script setup lang="ts">
import { TagCategoryCloudIcon } from '@modrinth/assets'
import { Avatar, IntlFormatted, Tooltip, useVIntl } from '@modrinth/ui'

import type { SharedInstanceOwner } from '@/features/library/library-instance'
import { libraryInstanceMessages } from '@/features/library/messages'

defineProps<{
	owner: SharedInstanceOwner | null
	isOwner: boolean
	compact: boolean
}>()

const { formatMessage } = useVIntl()
</script>

<template>
	<Tooltip
		placement="top"
		class="absolute z-[2]"
		:class="compact ? 'left-0 top-0' : 'left-1.5 top-1.5'"
	>
		<span
			class="m3-shared-badge flex items-center justify-center rounded-full bg-white/70 text-surface-1"
			:class="compact ? 'size-4' : 'size-6'"
			role="img"
			:aria-label="
				isOwner || !owner
					? formatMessage(libraryInstanceMessages.sharedByYou)
					: formatMessage(libraryInstanceMessages.sharedBy, { name: owner.name })
			"
		>
			<TagCategoryCloudIcon :class="compact ? 'size-2.5' : 'size-4'" class="[stroke-width:2.5]" />
		</span>
		<template #popper>
			<span v-if="!isOwner && owner">
				<IntlFormatted
					:message-id="libraryInstanceMessages.sharedByOwner"
					:values="{ name: owner.name }"
				>
					<template #owner="{ children }">
						<Avatar
							:src="owner.avatarUrl"
							cache-icon
							:tint-by="owner.name"
							size="18px"
							alt=""
							:circle="owner.type === 'user'"
							no-shadow
							class="mx-1 inline-block align-middle"
						/>
						<component :is="() => children" />
					</template>
				</IntlFormatted>
			</span>
			<span v-else>{{ formatMessage(libraryInstanceMessages.sharedByYou) }}</span>
		</template>
	</Tooltip>
</template>

<style scoped>
html.app-frosted:not(.retro-mode) .m3-shared-badge {
	background-color: var(--md-sys-color-secondary-container);
	color: var(--md-sys-color-on-secondary-container);
	border: 1px solid color-mix(in srgb, var(--md-sys-color-outline-variant) 70%, transparent);
	box-shadow: var(--shadow-card);
}
</style>
