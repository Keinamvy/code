import { defineMessages } from '#ui/composables'

export const appearanceSettingsMessages = defineMessages({
	colorThemeTitle: {
		id: 'settings.display.theme.title',
		defaultMessage: 'Color theme',
	},
	colorThemeDescription: {
		id: 'settings.display.theme.description',
		defaultMessage: 'Select your preferred color theme across Modrinth.',
	},
	syncAcrossDevicesTitle: {
		id: 'settings.display.theme.sync-across-devices',
		defaultMessage: 'Sync theme across devices',
	},
	syncAcrossDevicesDescription: {
		id: 'settings.display.theme.sync-across-devices.description',
		defaultMessage:
			"Use this theme everywhere you're signed in. Turn this off to keep a separate theme on this device.",
	},
	syncAcrossDevicesSignedOutTooltip: {
		id: 'settings.display.theme.sync-across-devices.sign-in-tooltip',
		defaultMessage: 'Sign into Modrinth to sync theme',
	},
	projectListLayoutsTitle: {
		id: 'settings.display.project-list-layouts.title',
		defaultMessage: 'Project list layouts',
	},
	projectListLayoutsDescription: {
		id: 'settings.display.project-list-layouts.description',
		defaultMessage: 'Select your preferred layout for each page that displays project lists.',
	},
	mod: {
		id: 'settings.display.project-list-layouts.mod',
		defaultMessage: 'Mods page',
	},
	plugin: {
		id: 'settings.display.project-list-layouts.plugin',
		defaultMessage: 'Plugins page',
	},
	datapack: {
		id: 'settings.display.project-list-layouts.datapack',
		defaultMessage: 'Data Packs page',
	},
	shader: {
		id: 'settings.display.project-list-layouts.shader',
		defaultMessage: 'Shaders page',
	},
	resourcepack: {
		id: 'settings.display.project-list-layouts.resourcepack',
		defaultMessage: 'Resource Packs page',
	},
	modpack: {
		id: 'settings.display.project-list-layouts.modpack',
		defaultMessage: 'Modpacks page',
	},
	server: {
		id: 'settings.display.project-list-layouts.server',
		defaultMessage: 'Servers page',
	},
	user: {
		id: 'settings.display.project-list-layouts.user',
		defaultMessage: 'User profile pages',
	},
	advancedRenderingTitle: {
		id: 'settings.display.sidebar.advanced-rendering.title',
		defaultMessage: 'Advanced rendering',
	},
	advancedRenderingDescription: {
		id: 'settings.display.sidebar.advanced-rendering.description',
		defaultMessage:
			'Enables advanced rendering such as blur effects that may cause performance issues without hardware-accelerated rendering.',
	},
	externalLinksNewTabTitle: {
		id: 'settings.display.sidebar.external-links-new-tab.title',
		defaultMessage: 'Open external links in new tab',
	},
	externalLinksNewTabDescription: {
		id: 'settings.display.sidebar.external-links-new-tab.description',
		defaultMessage:
			'Make links which go outside of Modrinth open in a new tab. No matter this setting, links on the same domain and in Markdown descriptions will open in the same tab, and links on ads and edit pages will open in a new tab.',
	},
	rightAlignedFiltersSidebarTitle: {
		id: 'settings.display.sidebar.right-aligned-filters-sidebar.title',
		defaultMessage: 'Right-aligned filters sidebar on search pages',
	},
	rightAlignedFiltersSidebarDescription: {
		id: 'settings.display.sidebar.right-aligned-filters-sidebar.description',
		defaultMessage: 'Aligns the filters sidebar to the right of the search results.',
	},
	leftAlignedContentSidebarTitle: {
		id: 'settings.display.sidebar.left-aligned-content-sidebar.title',
		defaultMessage: 'Left-aligned sidebar on content pages',
	},
	leftAlignedContentSidebarDescription: {
		id: 'settings.display.sidebar.left-aligned-content-sidebar.description',
		defaultMessage: "Aligns the sidebar to the left of the page's content.",
	},
	nativeDecorationsTitle: {
		id: 'app.appearance-settings.native-decorations.title',
		defaultMessage: 'System window frame',
	},
	nativeDecorationsDescription: {
		id: 'app.appearance-settings.native-decorations.description',
		defaultMessage:
			"Use your operating system's title bar and window controls. Requires an app restart.",
	},
	backgroundTitle: {
		id: 'app.appearance-settings.background.title',
		defaultMessage: 'Custom background',
	},
	backgroundDescription: {
		id: 'app.appearance-settings.background.description',
		defaultMessage:
			'Display a custom wallpaper behind frosted desktop surfaces and tune glass blur and opacity.',
	},
	backgroundPreviewAriaLabel: {
		id: 'app.appearance-settings.background.preview.aria-label',
		defaultMessage: 'Custom background and frosted glass preview',
	},
	backgroundPreviewPillLabel: {
		id: 'app.appearance-settings.background.preview.pill-label',
		defaultMessage: 'Frosted glass preview',
	},
	backgroundPreviewEmptyLabel: {
		id: 'app.appearance-settings.background.preview.empty-label',
		defaultMessage: 'No background image selected',
	},
	backgroundPreviewOpaqueBadge: {
		id: 'app.appearance-settings.background.preview.opaque-badge',
		defaultMessage: 'Opaque fallback',
	},
	backgroundPreviewReadout: {
		id: 'app.appearance-settings.background.preview.readout',
		defaultMessage: '{blur} px · {opacity}%',
	},
	backgroundChooseImage: {
		id: 'app.appearance-settings.background.choose-image',
		defaultMessage: 'Choose image',
	},
	backgroundReset: {
		id: 'app.appearance-settings.background.reset',
		defaultMessage: 'Reset background',
	},
	backgroundBlurTitle: {
		id: 'app.appearance-settings.background.blur.title',
		defaultMessage: 'Blur intensity',
	},
	backgroundBlurDescription: {
		id: 'app.appearance-settings.background.blur.description',
		defaultMessage: 'Controls how strongly frosted chrome blurs the background behind it.',
	},
	backgroundBlurValue: {
		id: 'app.appearance-settings.background.blur.value',
		defaultMessage: '{value} px',
	},
	backgroundGlassOpacityTitle: {
		id: 'app.appearance-settings.background.glass-opacity.title',
		defaultMessage: 'Frosted glass opacity',
	},
	backgroundGlassOpacityDescription: {
		id: 'app.appearance-settings.background.glass-opacity.description',
		defaultMessage: 'Adjusts the surface tint density over the blurred backdrop.',
	},
	backgroundDimTitle: {
		id: 'app.appearance-settings.background.dim.title',
		defaultMessage: 'Background dim',
	},
	backgroundDimDescription: {
		id: 'app.appearance-settings.background.dim.description',
		defaultMessage: 'Darkens the wallpaper scrim so content cards and labels remain legible.',
	},
	backgroundPercentValue: {
		id: 'app.appearance-settings.background.percent-value',
		defaultMessage: '{value}%',
	},
	backgroundOpaqueFallbackAdvancedOff: {
		id: 'app.appearance-settings.background.opaque-fallback.advanced-off',
		defaultMessage:
			'Advanced rendering is disabled, so glass blur uses the opaque Material 3 fallback.',
	},
	backgroundOpaqueFallbackReducedTransparency: {
		id: 'app.appearance-settings.background.opaque-fallback.reduced-transparency',
		defaultMessage:
			'Reduced transparency is active in your system settings, so glass blur uses the opaque Material 3 fallback.',
	},
	dynamicColorTitle: {
		id: 'app.appearance-settings.dynamic-color.title',
		defaultMessage: 'Dynamic color',
	},
	dynamicColorDescription: {
		id: 'app.appearance-settings.dynamic-color.description',
		defaultMessage:
			'Generate Material You accent and tonal surfaces from your background, a custom accent color, or Modrinth green.',
	},
	dynamicColorModeAriaLabel: {
		id: 'app.appearance-settings.dynamic-color.mode.aria-label',
		defaultMessage: 'Dynamic color source',
	},
	dynamicColorModeAuto: {
		id: 'app.appearance-settings.dynamic-color.mode.auto',
		defaultMessage: 'Auto from background',
	},
	dynamicColorModeCustom: {
		id: 'app.appearance-settings.dynamic-color.mode.custom',
		defaultMessage: 'Custom accent',
	},
	dynamicColorModeBrand: {
		id: 'app.appearance-settings.dynamic-color.mode.brand',
		defaultMessage: 'Modrinth green',
	},
	dynamicColorCustomPickerLabel: {
		id: 'app.appearance-settings.dynamic-color.custom.picker-label',
		defaultMessage: 'Accent color',
	},
	dynamicColorCustomPickerAriaLabel: {
		id: 'app.appearance-settings.dynamic-color.custom.picker-aria-label',
		defaultMessage: 'Choose custom accent color',
	},
	dynamicColorCustomHexLabel: {
		id: 'app.appearance-settings.dynamic-color.custom.hex-label',
		defaultMessage: 'Hex color',
	},
	dynamicColorCustomHexPlaceholder: {
		id: 'app.appearance-settings.dynamic-color.custom.hex-placeholder',
		defaultMessage: '#1BD96A',
	},
	dynamicColorCustomHexError: {
		id: 'app.appearance-settings.dynamic-color.custom.hex-error',
		defaultMessage: 'Enter a valid 3- or 6-digit hex color such as #1BD96A.',
	},
	dynamicColorSwatchesLabel: {
		id: 'app.appearance-settings.dynamic-color.swatches.label',
		defaultMessage: 'Curated presets',
	},
	dynamicColorPaletteTitle: {
		id: 'app.appearance-settings.dynamic-color.palette.title',
		defaultMessage: 'Active Material You palette',
	},
	dynamicColorSeedLabel: {
		id: 'app.appearance-settings.dynamic-color.palette.seed',
		defaultMessage: 'Seed {hex}',
	},
	dynamicColorRolePrimary: {
		id: 'app.appearance-settings.dynamic-color.role.primary',
		defaultMessage: 'Primary',
	},
	dynamicColorRoleContainer: {
		id: 'app.appearance-settings.dynamic-color.role.container',
		defaultMessage: 'Container',
	},
	dynamicColorRoleSecondary: {
		id: 'app.appearance-settings.dynamic-color.role.secondary',
		defaultMessage: 'Secondary',
	},
	dynamicColorRoleTertiary: {
		id: 'app.appearance-settings.dynamic-color.role.tertiary',
		defaultMessage: 'Tertiary',
	},
	dynamicColorRoleSurface: {
		id: 'app.appearance-settings.dynamic-color.role.surface',
		defaultMessage: 'Surface',
	},
	swatchModrinthGreen: {
		id: 'app.appearance-settings.dynamic-color.swatch.modrinth-green',
		defaultMessage: 'Modrinth Green',
	},
	swatchOceanBlue: {
		id: 'app.appearance-settings.dynamic-color.swatch.ocean-blue',
		defaultMessage: 'Ocean Blue',
	},
	swatchCobaltIndigo: {
		id: 'app.appearance-settings.dynamic-color.swatch.cobalt-indigo',
		defaultMessage: 'Cobalt Indigo',
	},
	swatchAmethystViolet: {
		id: 'app.appearance-settings.dynamic-color.swatch.amethyst-violet',
		defaultMessage: 'Amethyst Violet',
	},
	swatchRoseBerry: {
		id: 'app.appearance-settings.dynamic-color.swatch.rose-berry',
		defaultMessage: 'Rose Berry',
	},
	swatchCrimsonCoral: {
		id: 'app.appearance-settings.dynamic-color.swatch.crimson-coral',
		defaultMessage: 'Crimson Coral',
	},
	swatchAmberGold: {
		id: 'app.appearance-settings.dynamic-color.swatch.amber-gold',
		defaultMessage: 'Amber Gold',
	},
	swatchSeafoamTeal: {
		id: 'app.appearance-settings.dynamic-color.swatch.seafoam-teal',
		defaultMessage: 'Seafoam Teal',
	},
})
