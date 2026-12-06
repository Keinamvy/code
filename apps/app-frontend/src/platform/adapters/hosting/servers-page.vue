<script setup lang="ts">
import type { Labrinth } from '@modrinth/api-client'
import { ServerStackIcon } from '@modrinth/assets'
import { injectModrinthClient, ServersManagePageIndex } from '@modrinth/ui'
import { useQuery } from '@tanstack/vue-query'
import { computed } from 'vue'

import { config } from '@/config'
import { useRootBreadcrumb } from '@/shared/breadcrumbs'

const stripePublishableKey = (config.stripePublishableKey as string) || ''

const client = injectModrinthClient()

useRootBreadcrumb({
	slot: 'root',
	id: 'servers',
	label: 'Hosting',
	to: '/hosting/manage/',
	visual: { type: 'icon', component: ServerStackIcon },
})

const { data: products } = useQuery({
	queryKey: ['billing', 'products'],
	queryFn: () => client.labrinth.billing_internal.getProducts(),
})

const resolvedProducts = computed<Labrinth.Billing.Internal.Product[]>(() => products.value ?? [])
</script>

<template>
	<div class="m3-hosting-servers-page">
		<ServersManagePageIndex
			:stripe-publishable-key="stripePublishableKey"
			:products="resolvedProducts"
		/>
	</div>
</template>

<style scoped>
html.app-frosted:not(.retro-mode)
	.m3-hosting-servers-page
	:deep([data-pyro-server-list-root] > div:has(#search)) {
	position: sticky;
	top: 0.5rem;
	z-index: 15;
	padding: 0.75rem 1rem;
	border-radius: var(--md-sys-shape-corner-large, 1rem);
	background-color: var(--glass-surface-chrome);
	border: 1px solid var(--glass-border);
	box-shadow: var(--glass-specular);
	backdrop-filter: blur(var(--glass-blur)) saturate(1.2);
	-webkit-backdrop-filter: blur(var(--glass-blur)) saturate(1.2);
}

html.app-frosted.app-frosted-opaque:not(.retro-mode)
	.m3-hosting-servers-page
	:deep([data-pyro-server-list-root] > div:has(#search)) {
	background-color: var(--md-sys-color-surface-container-low);
	backdrop-filter: none;
	-webkit-backdrop-filter: none;
}

@media (prefers-reduced-transparency: reduce) {
	html.app-frosted:not(.retro-mode)
		.m3-hosting-servers-page
		:deep([data-pyro-server-list-root] > div:has(#search)) {
		background-color: var(--md-sys-color-surface-container-low);
		backdrop-filter: none;
		-webkit-backdrop-filter: none;
	}
}

html.app-frosted:not(.retro-mode)
	.m3-hosting-servers-page
	:deep([data-pyro-server-list-root] .bg-bg-raised) {
	background-color: var(--glass-surface-card);
	border-color: var(--glass-border);
	border-radius: var(--md-sys-shape-corner-large-increased, 1.25rem);
	box-shadow: var(--glass-specular), var(--shadow-card);
	backdrop-filter: blur(var(--glass-card-blur)) saturate(1.25);
	-webkit-backdrop-filter: blur(var(--glass-card-blur)) saturate(1.25);
}

html.app-frosted.app-frosted-opaque:not(.retro-mode)
	.m3-hosting-servers-page
	:deep([data-pyro-server-list-root] .bg-bg-raised) {
	background-color: var(--md-sys-color-surface-container);
	border-color: var(--md-sys-color-outline-variant);
	backdrop-filter: none;
	-webkit-backdrop-filter: none;
}

@media (prefers-reduced-transparency: reduce) {
	html.app-frosted:not(.retro-mode)
		.m3-hosting-servers-page
		:deep([data-pyro-server-list-root] .bg-bg-raised) {
		background-color: var(--md-sys-color-surface-container);
		border-color: var(--md-sys-color-outline-variant);
		backdrop-filter: none;
		-webkit-backdrop-filter: none;
	}
}

html.app-frosted:not(.retro-mode)
	.m3-hosting-servers-page
	:deep([data-pyro-server-list-root] .bg-surface-4) {
	background-color: var(--md-sys-color-surface-container-high);
	border-color: var(--md-sys-color-outline-variant);
}

@media (prefers-reduced-motion: reduce) {
	html.app-frosted:not(.retro-mode)
		.m3-hosting-servers-page
		:deep([data-pyro-server-list-root] .animate-pulse) {
		animation: none;
	}
}
</style>
