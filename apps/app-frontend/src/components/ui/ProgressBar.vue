<template>
	<div class="progress-bar">
		<div
			class="progress-bar__fill"
			:style="{
				width: `${progress}%`,
				'background-color': error ? 'var(--color-red)' : 'var(--color-brand)',
			}"
		></div>
	</div>
</template>

<script setup>
defineProps({
	progress: {
		type: Number,
		required: true,
		validator(value) {
			return value >= 0 && value <= 100
		},
	},
	error: {
		type: Boolean,
		default: false,
	},
})
</script>

<style scoped>
.progress-bar {
	width: 100%;
	height: 0.5rem;
	background-color: var(--color-button-bg);
	border-radius: var(--radius-lg);
	overflow: hidden;
}

.progress-bar__fill {
	height: 100%;
	transition: width 0.3s ease-out;
}

html.app-frosted:not(.retro-mode) .progress-bar {
	background-color: var(--md-sys-color-surface-container-highest);
	border-radius: var(--md-sys-shape-corner-full, 9999px);
}

html.app-frosted:not(.retro-mode) .progress-bar__fill {
	border-radius: var(--md-sys-shape-corner-full, 9999px);
}

@media (prefers-reduced-motion: reduce) {
	.progress-bar__fill {
		transition: none;
	}
}
</style>
