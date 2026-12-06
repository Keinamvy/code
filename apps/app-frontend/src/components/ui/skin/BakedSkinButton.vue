<script setup lang="ts">
import { SkinButton } from '@modrinth/ui'
import { useIntersectionObserver } from '@vueuse/core'
import { computed, ref, watch } from 'vue'

import type { Cape, Skin } from '@/helpers/skins'
import { renderSkinPreview } from '@/platform/app-lib/skins/commands'

const props = defineProps<{
	skin: Skin
	capes: Cape[]
	selected: boolean
}>()
const button = ref<InstanceType<typeof SkinButton>>()
const visible = ref(false)
const url = ref<string>()
const capeTexture = computed(
	() => props.capes.find((cape) => cape.id === props.skin.cape_id)?.texture,
)
const key = computed(
	() => `${props.skin.texture_key}+${props.skin.variant}+${capeTexture.value ?? 'no-cape'}`,
)

useIntersectionObserver(
	button,
	([entry]) => {
		visible.value = entry?.isIntersecting ?? false
	},
	{ rootMargin: '200px' },
)

watch(
	[visible, key],
	([isVisible], _, onCleanup) => {
		url.value = undefined
		if (!isVisible) return
		let active = true
		onCleanup(() => {
			active = false
		})
		void renderSkinPreview(props.skin, capeTexture.value)
			.then((result) => {
				if (active) url.value = result
			})
			.catch((error) => console.warn('Could not load skin preview', error))
	},
	{ immediate: true },
)
</script>

<template>
	<SkinButton ref="button" class="m3-skin-card" :selected="selected" :forward-image-src="url">
		<template v-for="(_, name) in $slots" #[name]="slotProps">
			<slot :name="name" v-bind="slotProps ?? {}" />
		</template>
	</SkinButton>
</template>

<style scoped>
html.app-frosted:not(.retro-mode) .m3-skin-card {
	background: var(--glass-surface-card);
	border-color: var(--glass-border);
	border-radius: var(--md-sys-shape-corner-large-increased, 1.25rem);
	box-shadow: var(--glass-specular), var(--shadow-card);
	backdrop-filter: blur(var(--glass-card-blur)) saturate(1.25);
	-webkit-backdrop-filter: blur(var(--glass-card-blur)) saturate(1.25);
	transition:
		background-color 180ms cubic-bezier(0.2, 0, 0, 1),
		border-color 180ms cubic-bezier(0.2, 0, 0, 1),
		box-shadow 180ms cubic-bezier(0.2, 0, 0, 1);
}

html.app-frosted:not(.retro-mode) .m3-skin-card:not(.skin-button--disabled):hover,
html.app-frosted:not(.retro-mode) .m3-skin-card:not(.skin-button--disabled):focus-within {
	background: var(--glass-surface-card-hover);
	border-color: var(--md-sys-color-outline);
	box-shadow: var(--glass-specular), var(--shadow-card);
}

html.app-frosted:not(.retro-mode) .m3-skin-card.skin-button--active:not(.skin-button--selected) {
	border-color: color-mix(
		in srgb,
		var(--md-sys-color-primary) 65%,
		var(--md-sys-color-outline-variant)
	);
}

html.app-frosted:not(.retro-mode) .m3-skin-card.skin-button--selected,
html.app-frosted:not(.retro-mode) .m3-skin-card.skin-button--selected:hover,
html.app-frosted:not(.retro-mode) .m3-skin-card.skin-button--selected:focus-within {
	background: color-mix(
		in srgb,
		var(--md-sys-color-primary-container) 48%,
		var(--glass-surface-card-hover)
	);
	border-color: var(--md-sys-color-primary);
	box-shadow:
		0 0 0 1px var(--md-sys-color-primary),
		var(--glass-specular),
		0 4px 12px color-mix(in srgb, var(--md-sys-color-primary) 20%, transparent);
	filter: none;
}

html.app-frosted.app-frosted-opaque:not(.retro-mode) .m3-skin-card {
	background: var(--md-sys-color-surface-container);
	border-color: var(--md-sys-color-outline-variant);
	backdrop-filter: none;
	-webkit-backdrop-filter: none;
}

html.app-frosted.app-frosted-opaque:not(.retro-mode)
	.m3-skin-card:not(.skin-button--disabled):hover,
html.app-frosted.app-frosted-opaque:not(.retro-mode)
	.m3-skin-card:not(.skin-button--disabled):focus-within {
	background: var(--md-sys-color-surface-container-high);
}

html.app-frosted.app-frosted-opaque:not(.retro-mode) .m3-skin-card.skin-button--selected,
html.app-frosted.app-frosted-opaque:not(.retro-mode) .m3-skin-card.skin-button--selected:hover,
html.app-frosted.app-frosted-opaque:not(.retro-mode)
	.m3-skin-card.skin-button--selected:focus-within {
	background: color-mix(
		in srgb,
		var(--md-sys-color-primary-container) 38%,
		var(--md-sys-color-surface-container-high)
	);
}

@media (prefers-reduced-transparency: reduce) {
	html.app-frosted:not(.retro-mode) .m3-skin-card {
		background: var(--md-sys-color-surface-container);
		border-color: var(--md-sys-color-outline-variant);
		backdrop-filter: none;
		-webkit-backdrop-filter: none;
	}

	html.app-frosted:not(.retro-mode) .m3-skin-card:not(.skin-button--disabled):hover,
	html.app-frosted:not(.retro-mode) .m3-skin-card:not(.skin-button--disabled):focus-within {
		background: var(--md-sys-color-surface-container-high);
	}

	html.app-frosted:not(.retro-mode) .m3-skin-card.skin-button--selected,
	html.app-frosted:not(.retro-mode) .m3-skin-card.skin-button--selected:hover,
	html.app-frosted:not(.retro-mode) .m3-skin-card.skin-button--selected:focus-within {
		background: color-mix(
			in srgb,
			var(--md-sys-color-primary-container) 38%,
			var(--md-sys-color-surface-container-high)
		);
	}
}

html.app-frosted:not(.retro-mode) .m3-skin-card:has(:focus-visible) {
	outline: 2px solid var(--md-sys-color-primary);
	outline-offset: 2px;
}

@media (prefers-reduced-motion: reduce) {
	html.app-frosted:not(.retro-mode) .m3-skin-card {
		transition: none;
	}
}
</style>
