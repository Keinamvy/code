<script setup lang="ts">
import { ArrowUpDownIcon, LayoutGridIcon, SearchIcon, SquarePlusIcon } from '@modrinth/assets'
import {
	Button,
	Combobox,
	type ComboboxOption,
	defineMessages,
	Input,
	useVIntl,
} from '@modrinth/ui'

const search = defineModel<string>('search', { required: true })
const sort = defineModel<string>('sort', { required: true })
const group = defineModel<string>('group', { required: true })

defineProps<{
	sortOptions: ComboboxOption<string>[]
	groupOptions: ComboboxOption<string>[]
}>()

const emit = defineEmits<{
	(e: 'new-group'): void
}>()

const { formatMessage } = useVIntl()
const messages = defineMessages({
	search: { id: 'app.screenshots.search', defaultMessage: 'Search' },
	newGroup: { id: 'app.screenshots.group.new', defaultMessage: 'New group' },
	sortBy: { id: 'app.screenshots.sort-by', defaultMessage: 'Sort by' },
	groupBy: { id: 'app.screenshots.group-by', defaultMessage: 'Group by' },
})
</script>

<template>
	<div class="m3-screenshots-toolbar flex flex-col gap-2">
		<div class="flex flex-wrap gap-2">
			<Input
				v-model="search"
				:icon="SearchIcon"
				type="text"
				:placeholder="formatMessage(messages.search)"
				clearable
				wrapper-class="min-w-[16rem] flex-1"
			/>
			<Button @click="emit('new-group')">
				<SquarePlusIcon />
				{{ formatMessage(messages.newGroup) }}
			</Button>
		</div>
		<div class="flex flex-wrap items-center gap-2">
			<Combobox
				v-model="sort"
				class="w-max"
				:options="sortOptions"
				:show-icon-in-selected="false"
				dropdown-min-width="160px"
			>
				<template #prefix>
					<ArrowUpDownIcon
						class="size-5 text-primary"
						:aria-label="formatMessage(messages.sortBy)"
					/>
				</template>
				<template #selected="{ label }">
					<span>{{ label }}</span>
				</template>
			</Combobox>
			<Combobox
				v-model="group"
				class="w-max"
				:options="groupOptions"
				:show-icon-in-selected="false"
				dropdown-min-width="160px"
			>
				<template #prefix>
					<LayoutGridIcon
						class="size-5 text-primary"
						:aria-label="formatMessage(messages.groupBy)"
					/>
				</template>
				<template #selected="{ label }">
					<span>{{ label }}</span>
				</template>
			</Combobox>
		</div>
	</div>
</template>

<style scoped>
html.app-frosted:not(.retro-mode) .m3-screenshots-toolbar {
	position: sticky;
	top: 0.5rem;
	z-index: 15;
	padding: 0.75rem;
	border-radius: var(--md-sys-shape-corner-large, 1rem);
	background-color: var(--glass-surface-chrome);
	border: 1px solid var(--glass-border);
	box-shadow: var(--glass-specular);
	backdrop-filter: blur(var(--glass-blur)) saturate(1.2);
	-webkit-backdrop-filter: blur(var(--glass-blur)) saturate(1.2);
}

html.app-frosted.app-frosted-opaque:not(.retro-mode) .m3-screenshots-toolbar {
	background-color: var(--md-sys-color-surface-container-low);
	backdrop-filter: none;
	-webkit-backdrop-filter: none;
}

@media (prefers-reduced-transparency: reduce) {
	html.app-frosted:not(.retro-mode) .m3-screenshots-toolbar {
		background-color: var(--md-sys-color-surface-container-low);
		backdrop-filter: none;
		-webkit-backdrop-filter: none;
	}
}
</style>
