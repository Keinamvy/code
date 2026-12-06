<template>
	<div class="gallery">
		<Card v-for="(image, index) in filteredGallery" :key="image.url" class="gallery-item">
			<a @click="expandImage(index)">
				<img :src="image.url" :alt="image.title" class="gallery-image" />
			</a>
			<div class="gallery-body">
				<h3>{{ image.title }}</h3>
				{{ image.description }}
			</div>
			<span class="gallery-time">
				<CalendarIcon />
				{{ formatDate(new Date(image.created)) }}
			</span>
		</Card>
	</div>
	<ImageViewerEditor ref="galleryViewer" :items="galleryViewerItems" editor="disabled">
		<template #actions="{ item }">
			<Button
				type="quiet"
				class="!w-9 !rounded-full !p-0"
				aria-label="Open image in new tab"
				@click="openUrl(item.src)"
			>
				<ExternalIcon aria-hidden="true" />
			</Button>
		</template>
	</ImageViewerEditor>
</template>

<script setup>
import { CalendarIcon, ExternalIcon } from '@modrinth/assets'
import { Button, Card, ImageViewerEditor, useFormatDateTime } from '@modrinth/ui'
import { openUrl } from '@tauri-apps/plugin-opener'
import { computed, ref } from 'vue'

const MC_SERVER_BANNER_NAME = '__mc_server_banner__'

const formatDate = useFormatDateTime({
	year: 'numeric',
	month: 'long',
	day: 'numeric',
})

const props = defineProps({
	project: {
		type: Object,
		default: () => ({}),
	},
})

const filteredGallery = computed(
	() => props.project.gallery?.filter((img) => img.title !== MC_SERVER_BANNER_NAME) ?? [],
)

const galleryViewer = ref()
const galleryViewerItems = computed(() =>
	filteredGallery.value.map((image) => ({
		id: image.url,
		src: image.raw_url ?? 'https://cdn.modrinth.com/placeholder-banner.svg',
		alt: image.title || 'Gallery image',
		title: image.title,
		description: image.description,
	})),
)

const expandImage = (index) => {
	galleryViewer.value?.show(index)
}
</script>

<style scoped lang="scss">
.gallery {
	display: grid;
	grid-template-columns: repeat(auto-fill, minmax(20rem, 1fr));
	width: 100%;
	gap: 1rem;
}

.gallery-item {
	padding: 0;
	overflow: hidden;
	margin: 0;
	display: flex;
	flex-direction: column;

	.gallery-image {
		width: 100%;
		aspect-ratio: 2/1;
		object-fit: cover;
		object-position: center;
	}

	.gallery-body {
		flex-grow: 1;
		padding: 1rem;
	}

	.gallery-time {
		padding: 0 1rem 1rem;
		vertical-align: center;
	}
}

html.app-frosted:not(.retro-mode) .gallery-item {
	background-color: var(--glass-surface-card);
	border-color: var(--glass-border);
	border-radius: var(--md-sys-shape-corner-large, 1rem);
	box-shadow: var(--glass-specular), var(--shadow-card);
	backdrop-filter: blur(var(--glass-card-blur)) saturate(1.25);
	-webkit-backdrop-filter: blur(var(--glass-card-blur)) saturate(1.25);
	transition:
		background-color 180ms cubic-bezier(0.2, 0, 0, 1),
		border-color 180ms cubic-bezier(0.2, 0, 0, 1),
		transform 180ms cubic-bezier(0.2, 0, 0, 1);

	&:hover {
		background-color: var(--glass-surface-card-hover);
		border-color: var(--md-sys-color-outline);
	}

	.gallery-image {
		transition: transform 240ms cubic-bezier(0.2, 0, 0, 1);
	}

	&:hover .gallery-image {
		transform: scale(1.02);
	}

	.gallery-body {
		color: var(--md-sys-color-on-surface-variant);

		h3 {
			color: var(--md-sys-color-on-surface);
		}
	}

	.gallery-time {
		display: inline-flex;
		align-items: center;
		gap: 0.375rem;
		color: var(--md-sys-color-on-surface-variant);
		font-size: 0.875rem;
	}
}

html.app-frosted.app-frosted-opaque:not(.retro-mode) .gallery-item {
	background-color: var(--md-sys-color-surface-container);
	border-color: var(--md-sys-color-outline-variant);
	backdrop-filter: none;
	-webkit-backdrop-filter: none;

	&:hover {
		background-color: var(--md-sys-color-surface-container-high);
	}
}

@media (prefers-reduced-transparency: reduce) {
	html.app-frosted:not(.retro-mode) .gallery-item {
		background-color: var(--md-sys-color-surface-container);
		border-color: var(--md-sys-color-outline-variant);
		backdrop-filter: none;
		-webkit-backdrop-filter: none;

		&:hover {
			background-color: var(--md-sys-color-surface-container-high);
		}
	}
}

@media (prefers-reduced-motion: reduce) {
	html.app-frosted:not(.retro-mode) .gallery-item,
	html.app-frosted:not(.retro-mode) .gallery-item .gallery-image {
		transition: none;
		transform: none !important;
	}
}
</style>
