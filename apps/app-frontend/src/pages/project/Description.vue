<template>
	<Card class="m3-project-description-card">
		<ProjectPageDescription :description="project.body" />
	</Card>
</template>

<script setup>
import { Card, ProjectPageDescription } from '@modrinth/ui'

defineProps({
	project: {
		type: Object,
		default: () => {},
	},
})
</script>

<script>
export default {
	name: 'Description',
}
</script>

<style scoped lang="scss">
html.app-frosted:not(.retro-mode) .m3-project-description-card {
	padding: 1.5rem;
	background-color: var(--md-sys-color-surface-container);
	border: 1px solid var(--md-sys-color-outline-variant);
	border-radius: var(--md-sys-shape-corner-large-increased, 1.25rem);
	color: var(--md-sys-color-on-surface);
	backdrop-filter: none;
	-webkit-backdrop-filter: none;

	:deep(.markdown-body) {
		color: var(--md-sys-color-on-surface);

		h1,
		h2,
		h3,
		h4,
		h5,
		h6 {
			color: var(--md-sys-color-on-surface);
		}

		p,
		li,
		td,
		th {
			color: var(--md-sys-color-on-surface);
		}

		blockquote {
			color: var(--md-sys-color-on-surface-variant);
			border-left-color: var(--md-sys-color-outline);
		}

		hr {
			background-color: var(--md-sys-color-outline-variant);
			border-color: var(--md-sys-color-outline-variant);
		}

		a {
			color: var(--md-sys-color-primary);
			text-decoration: underline;
			text-underline-offset: 2px;

			&:hover,
			&:focus-visible {
				filter: none;
				text-decoration: none;
			}
		}
	}
}
</style>
