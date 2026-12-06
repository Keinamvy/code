<template>
	<div class="m3-share-empty-state">
		<EmptyState type="empty-inbox">
			<template #heading>{{ heading }}</template>
			<template #description
				><slot name="description">{{ description }}</slot></template
			>
			<template v-if="$slots.actions" #actions><slot name="actions" /></template>
		</EmptyState>
	</div>
</template>

<script setup lang="ts">
import { EmptyState } from '@modrinth/ui'

defineProps<{ heading: string; description?: string }>()
</script>

<style scoped>
html.app-frosted:not(.retro-mode) .m3-share-empty-state {
	background-color: var(--md-sys-color-surface-container);
	border: 1px solid var(--md-sys-color-outline-variant);
	border-radius: var(--md-sys-shape-corner-extra-large, 1.75rem);
	box-shadow: var(--shadow-card);
	padding: 1.5rem;
	backdrop-filter: none;
	-webkit-backdrop-filter: none;
}
</style>
