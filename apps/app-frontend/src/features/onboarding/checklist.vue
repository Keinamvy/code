<script setup lang="ts">
import { CheckIcon, RadioButtonIcon } from '@modrinth/assets'
import { Accordion, defineMessages, useVIntl } from '@modrinth/ui'
import { computed, onUnmounted, ref } from 'vue'

import { injectOnboardingChecklist } from '@/providers/onboarding-checklist'

const emit = defineEmits<{
	'create-instance': []
	'login-minecraft': []
	'login-modrinth': []
}>()

const { formatMessage } = useVIntl()
const {
	hasCreatedInstance,
	hasLoggedIntoMinecraft,
	hasLoggedIntoModrinth,
	isReady,
	showChecklist,
} = injectOnboardingChecklist()
const collapsedCornersVisible = ref(false)
let collapseTimer: ReturnType<typeof setTimeout> | undefined

const messages = defineMessages({
	title: {
		id: 'onboarding-checklist.title',
		defaultMessage: 'Getting started',
	},
	createInstance: {
		id: 'onboarding-checklist.create-instance',
		defaultMessage: 'Create first instance',
	},
	loginMinecraft: {
		id: 'onboarding-checklist.login-minecraft',
		defaultMessage: 'Sign in to Minecraft',
	},
	loginModrinth: {
		id: 'onboarding-checklist.login-modrinth',
		defaultMessage: 'Sign in to Modrinth',
	},
})

const steps = computed(() => [
	{
		id: 'create-instance',
		label: formatMessage(messages.createInstance),
		complete: hasCreatedInstance.value,
		action: () => emit('create-instance'),
	},
	{
		id: 'login-minecraft',
		label: formatMessage(messages.loginMinecraft),
		complete: hasLoggedIntoMinecraft.value,
		action: () => emit('login-minecraft'),
	},
	{
		id: 'login-modrinth',
		label: formatMessage(messages.loginModrinth),
		complete: hasLoggedIntoModrinth.value,
		action: () => emit('login-modrinth'),
	},
])

const accordionButtonClass = computed(
	() =>
		`m3-onboarding-header flex w-full cursor-pointer items-center justify-between rounded-t-2xl border border-solid border-button-border bg-button-bg p-3 text-left text-contrast transition-[filter] motion-reduce:transition-none hover:brightness-110${collapsedCornersVisible.value ? ' rounded-b-2xl' : ''}`,
)

function handleAccordionOpen() {
	clearTimeout(collapseTimer)
	collapsedCornersVisible.value = false
}

function handleAccordionClose() {
	clearTimeout(collapseTimer)
	collapseTimer = setTimeout(() => {
		collapsedCornersVisible.value = true
	}, 300)
}

onUnmounted(() => clearTimeout(collapseTimer))
</script>

<template>
	<div
		v-if="isReady && showChecklist"
		class="m3-onboarding-divider border-0 border-b-[1px] border-solid border-[--brand-gradient-border] px-3 p-4"
	>
		<Accordion
			open-by-default
			class="m3-onboarding-card w-full overflow-hidden rounded-2xl text-base"
			:button-class="accordionButtonClass"
			content-class="m3-onboarding-body flex flex-col gap-2 rounded-b-2xl border border-t-0 border-solid border-surface-5 bg-button-bg p-3"
			@on-open="handleAccordionOpen"
			@on-close="handleAccordionClose"
		>
			<template #title>
				<span class="font-semibold leading-6">{{ formatMessage(messages.title) }}</span>
			</template>
			<button
				v-for="step in steps"
				:key="step.id"
				type="button"
				class="m3-onboarding-step flex h-10 w-full items-center gap-2 rounded-xl border border-solid border-button-border bg-button-bg px-4 py-2.5 text-left text-primary shadow-[0_1px_0.5px_rgb(0_0_0_/_12%)] transition-[filter] motion-reduce:transition-none"
				:class="
					step.complete
						? 'm3-onboarding-step--complete !cursor-default opacity-50'
						: 'cursor-pointer hover:brightness-110 active:brightness-90'
				"
				:disabled="step.complete"
				@click="step.action"
			>
				<span
					v-if="step.complete"
					class="m3-onboarding-check flex size-[18px] items-center justify-center rounded-full bg-primary mr-0.5 relative left-px"
				>
					<CheckIcon class="m3-onboarding-check-icon size-3 invert [stroke-width:3] top-px" />
				</span>
				<RadioButtonIcon v-else class="size-5 shrink-0" />
				<span
					class="min-w-0 truncate font-medium leading-5"
					:class="{ 'text-secondary line-through': step.complete }"
				>
					{{ step.label }}
				</span>
			</button>
		</Accordion>
	</div>
</template>

<style scoped>
html.app-frosted:not(.retro-mode) .m3-onboarding-divider {
	border-bottom-color: var(--md-sys-color-outline-variant);
}

html.app-frosted:not(.retro-mode) .m3-onboarding-card {
	border-radius: var(--md-sys-shape-corner-large, 1rem);
}

html.app-frosted:not(.retro-mode) :deep(.m3-onboarding-header) {
	background-color: var(--glass-surface-card);
	border-color: var(--glass-border);
	color: var(--md-sys-color-on-surface);
	backdrop-filter: blur(var(--glass-card-blur)) saturate(1.25);
	-webkit-backdrop-filter: blur(var(--glass-card-blur)) saturate(1.25);
	transition: background-color 180ms cubic-bezier(0.2, 0, 0, 1);
}

html.app-frosted:not(.retro-mode) :deep(.m3-onboarding-header:hover) {
	background-color: var(--glass-surface-card-hover);
	filter: none;
}

html.app-frosted:not(.retro-mode) :deep(.m3-onboarding-body) {
	background-color: var(--glass-surface-card-low);
	border-color: var(--glass-border);
	backdrop-filter: blur(var(--glass-card-blur)) saturate(1.25);
	-webkit-backdrop-filter: blur(var(--glass-card-blur)) saturate(1.25);
}

html.app-frosted.app-frosted-opaque:not(.retro-mode) :deep(.m3-onboarding-header) {
	background-color: var(--md-sys-color-surface-container);
	border-color: var(--md-sys-color-outline-variant);
	backdrop-filter: none;
	-webkit-backdrop-filter: none;
}

html.app-frosted.app-frosted-opaque:not(.retro-mode) :deep(.m3-onboarding-header:hover) {
	background-color: var(--md-sys-color-surface-container-high);
}

html.app-frosted.app-frosted-opaque:not(.retro-mode) :deep(.m3-onboarding-body) {
	background-color: var(--md-sys-color-surface-container-low);
	border-color: var(--md-sys-color-outline-variant);
	backdrop-filter: none;
	-webkit-backdrop-filter: none;
}

@media (prefers-reduced-transparency: reduce) {
	html.app-frosted:not(.retro-mode) :deep(.m3-onboarding-header) {
		background-color: var(--md-sys-color-surface-container);
		border-color: var(--md-sys-color-outline-variant);
		backdrop-filter: none;
		-webkit-backdrop-filter: none;
	}

	html.app-frosted:not(.retro-mode) :deep(.m3-onboarding-header:hover) {
		background-color: var(--md-sys-color-surface-container-high);
	}

	html.app-frosted:not(.retro-mode) :deep(.m3-onboarding-body) {
		background-color: var(--md-sys-color-surface-container-low);
		border-color: var(--md-sys-color-outline-variant);
		backdrop-filter: none;
		-webkit-backdrop-filter: none;
	}
}

html.app-frosted:not(.retro-mode) .m3-onboarding-step {
	background-color: var(--md-sys-color-surface-container-high);
	border-color: var(--md-sys-color-outline-variant);
	border-radius: var(--md-sys-shape-corner-medium, 0.75rem);
	color: var(--md-sys-color-on-surface);
	box-shadow: none;
	transition:
		background-color 180ms cubic-bezier(0.2, 0, 0, 1),
		border-color 180ms cubic-bezier(0.2, 0, 0, 1);
}

html.app-frosted:not(.retro-mode) .m3-onboarding-step:not(:disabled):hover {
	background-color: var(--md-sys-color-surface-container-highest);
	border-color: var(--md-sys-color-outline);
	filter: none;
}

html.app-frosted:not(.retro-mode) .m3-onboarding-step--complete {
	background-color: var(--md-sys-color-surface-container);
	opacity: 0.72;
}

html.app-frosted:not(.retro-mode) .m3-onboarding-check {
	background-color: var(--md-sys-color-primary);
}

html.app-frosted:not(.retro-mode) .m3-onboarding-check-icon {
	color: var(--md-sys-color-on-primary);
	filter: none;
}

@media (prefers-reduced-motion: reduce) {
	html.app-frosted:not(.retro-mode) :deep(.m3-onboarding-header),
	html.app-frosted:not(.retro-mode) .m3-onboarding-step {
		transition: none;
	}
}
</style>
