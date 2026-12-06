<template>
	<div class="m3-project-changelog"></div>
</template>

<script>
export default {
	name: 'Changelog',
}
</script>

<style scoped lang="scss">
html.app-frosted:not(.retro-mode) .m3-project-changelog:not(:empty) {
	padding: 1.5rem;
	background-color: var(--md-sys-color-surface-container);
	border: 1px solid var(--md-sys-color-outline-variant);
	border-radius: var(--md-sys-shape-corner-large-increased, 1.25rem);
	color: var(--md-sys-color-on-surface);
	backdrop-filter: none;
	-webkit-backdrop-filter: none;

	:deep(.markdown-body) {
		color: var(--md-sys-color-on-surface);

		a {
			color: var(--md-sys-color-primary);
		}
	}
}
</style>
