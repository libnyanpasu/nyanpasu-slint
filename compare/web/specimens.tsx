// The web side of `../specimens.json`. The Slint side is
// `crates/nyanpasu-material-compare/ui/specimens.slint`.
import type { ComponentProps, CSSProperties, FC, ReactNode } from 'react'
import CheckRounded from '~icons/material-symbols/check-rounded'
import ExpandMoreRounded from '~icons/material-symbols/expand-more-rounded'
import {
  Accordion,
  AccordionContent,
  AccordionItem,
  AccordionTrigger,
  ActionSwap,
  ActionSwapText,
  Alert,
  AlertAction,
  AlertContent,
  AlertDescription,
  AlertTitle,
  AnimatedTabs,
  AnimatedTabsItem,
  AppBar,
  AppBarActions,
  AppBarExpandedTitle,
  AppBarLeading,
  AppBarTitle,
  AssistChip,
  Badge,
  BadgeDot,
  BottomNavigationBar,
  BottomNavigationItem,
  Breadcrumb,
  BreadcrumbEllipsis,
  BreadcrumbItem,
  BreadcrumbLink,
  BreadcrumbList,
  BreadcrumbPage,
  BreadcrumbSeparator,
  Button,
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  Checkbox,
  ChipGroup,
  CircularProgress,
  CodeBlock,
  Collapsible,
  CollapsibleContent,
  CollapsibleTrigger,
  ConnectedButtonGroup,
  ConnectedButtonGroupItem,
  CopyButton,
  EmptyState,
  Field,
  FieldControl,
  FieldDescription,
  FieldError,
  FieldLabel,
  FilterChip,
  floatingSurfaceVariants,
  FloatingToolbar,
  FloatingToolbarButton,
  FloatingToolbarContainer,
  FloatingToolbarSeparator,
  GlassControlGroup,
  HighlightText,
  InlineCode,
  Input,
  InputChip,
  Item,
  ItemAction,
  ItemContent,
  ItemDescription,
  ItemGroup,
  ItemLeading,
  ItemSection,
  ItemSectionDescription,
  ItemSectionHeader,
  ItemSectionTitle,
  ItemSplitSwitch,
  ItemSwitch,
  ItemTitle,
  ItemValue,
  Kbd,
  Label,
  LinearProgress,
  MaterialShape,
  NavigationList,
  NavigationListGroup,
  NavigationListItem,
  NavigationListItemIcon,
  NavigationListItemText,
  NavigationListItemTrailing,
  NavigationSidebar,
  NavigationSidebarContent,
  NavigationSidebarItem,
  NavigationSidebarToggle,
  NoticeCard,
  NoticeStack,
  NumberStepper,
  NumericInput,
  PasswordInput,
  RadioCard,
  RadioGroup,
  RadioGroupItem,
  ScrollArea,
  SearchField,
  SegmentedButton,
  SegmentedButtonItem,
  Separator,
  Sidebar,
  SidebarContent,
  SidebarLabelItem,
  SidebarProvider,
  SidebarToggleButton,
  Skeleton,
  Slider,
  SliderSidebar,
  StandardButtonGroup,
  StandardButtonGroupItem,
  StorageBar,
  StorageBarLegend,
  StorageBarLegendItem,
  StorageBarLegendLabel,
  StorageBarLegendValue,
  StorageBarSegment,
  StorageBarTrack,
  SuggestionChip,
  Switch,
  SwitchItem,
  Textarea,
  TextMarquee,
} from '@nyanpasu/ui'

const VARIANTS = [
  'neutral',
  'primary',
  'secondary',
  'tertiary',
  'error',
  'outline',
] as const
/** The second is too small for its share, and the last too small to show. */
const SEGMENTS = [
  { tone: 'series-1', value: 50 },
  { tone: 'series-2', value: 0.1 },
  { tone: 'series-3', value: 30 },
  { tone: 'series-4', value: 10 },
  { tone: 'neutral', value: 10 },
  { tone: 'series-5', value: 0 },
] as const
/** The fonts for code differ by system. */
const SANS = { '--font-mono': 'var(--font-sans)' } as CSSProperties
const TONES = ['neutral', 'info', 'warning', 'error', 'success'] as const

/** What several small components stand on, to be compared as one. */
const Plate: FC<{ children: ReactNode }> = ({ children }) => (
  <div
    id="plate"
    className="bg-surface-container-lowest dark:bg-surface-container flex h-full w-full flex-col gap-2 p-2"
  >
    {children}
  </div>
)

/** Badges side by side, each where the width of the others does not move it. */
const Badges: FC<{ columns?: string; children: ReactNode }> = ({
  columns = 'auto-cols-[80px]',
  children,
}) => (
  <div
    id="plate"
    className={`bg-surface-container-lowest dark:bg-surface-container grid h-full w-full grid-flow-col items-center justify-items-start p-2 ${columns}`}
  >
    {children}
  </div>
)

/** Stands for whatever goes into a component, 40px wide. */
const Block: FC = () => <div className="bg-primary h-9 w-10" />

const ExampleCard: FC<ComponentProps<typeof Card>> = (props) => (
  <Card id="card" className="w-full" {...props}>
    <CardHeader>System proxy</CardHeader>
    <CardContent>
      <Block />
    </CardContent>
    <CardFooter>
      <Block />
    </CardFooter>
  </Card>
)

const Alerts: FC<{ variant: 'tonal' | 'outline' }> = ({ variant }) => (
  <Plate>
    {TONES.map((tone) => (
      <Alert key={tone} tone={tone} variant={variant} icon={<CheckRounded />}>
        <AlertContent>
          <AlertTitle>System proxy</AlertTitle>
          <AlertDescription>The port is taken</AlertDescription>
        </AlertContent>
      </Alert>
    ))}
  </Plate>
)

export const specimens: Record<string, FC<{ disabled: boolean }>> = {
  'text-regular': () => <span className="font-normal">System proxy</span>,
  'text-medium': () => <span className="font-medium">System proxy</span>,
  'text-semibold': () => <span className="font-semibold">System proxy</span>,
  'switch-on': (props) => <Switch defaultChecked {...props} />,
  'switch-off': (props) => <Switch {...props} />,
  'switch-loading': (props) => <Switch defaultChecked loading {...props} />,
  'switch-item': (props) => <SwitchItem {...props}>System proxy</SwitchItem>,
  'slider-medium': (props) => <Slider defaultValue={40} {...props} />,
  'slider-small': (props) => <Slider defaultValue={40} size="sm" {...props} />,
  'slider-full': (props) => <Slider defaultValue={100} {...props} />,
  'linear-progress-small': () => <LinearProgress value={60} />,
  'linear-progress-medium': () => <LinearProgress value={60} size="md" />,
  'linear-progress-large': () => <LinearProgress value={60} size="lg" />,
  'linear-progress-empty': () => <LinearProgress value={0} size="lg" />,
  'linear-progress-full': () => <LinearProgress value={100} size="md" />,
  'linear-progress-wavy': () => (
    <LinearProgress value={60} size="md" variant="wavy" />
  ),
  'linear-progress-wavy-small': () => (
    <LinearProgress value={60} variant="wavy" />
  ),
  'circular-progress': () => <CircularProgress value={60} />,
  'circular-progress-small': () => <CircularProgress value={60} size="sm" />,
  'circular-progress-thick': () => (
    <CircularProgress value={25} size="md" thickness="thick" />
  ),
  'circular-progress-empty': () => <CircularProgress value={0} />,
  'circular-progress-full': () => <CircularProgress value={100} />,
  'circular-progress-wavy': () => (
    <CircularProgress value={60} variant="wavy" />
  ),
  'circular-progress-wavy-indeterminate': () => (
    <CircularProgress indeterminate variant="wavy" />
  ),
  'linear-progress-early': () => <LinearProgress indeterminate size="md" />,
  'linear-progress-late': () => <LinearProgress indeterminate size="md" />,
  'circular-progress-early': () => <CircularProgress indeterminate />,
  'circular-progress-late': () => <CircularProgress indeterminate />,
  'circular-progress-later': () => <CircularProgress indeterminate />,
  separator: () => <Separator />,
  'separator-vertical': () => (
    <div className="h-10">
      <Separator orientation="vertical" />
    </div>
  ),
  // The fonts for keys differ by system.
  kbd: () => <Kbd style={{ fontFamily: 'var(--font-sans)' }}>Ctrl</Kbd>,
  'badge-medium': () => (
    <Badges>
      {VARIANTS.map((variant) => (
        <Badge key={variant} variant={variant}>
          Beta
        </Badge>
      ))}
    </Badges>
  ),
  'badge-small': () => (
    <Badges>
      {VARIANTS.map((variant) => (
        <Badge key={variant} size="sm" variant={variant}>
          Beta
        </Badge>
      ))}
    </Badges>
  ),
  'badge-count': () => (
    <Badges>
      {VARIANTS.map((variant) => (
        <Badge key={variant} size="count" variant={variant}>
          8
        </Badge>
      ))}
    </Badges>
  ),
  'badge-dot': () => (
    <Badges>
      {VARIANTS.map((variant) => (
        <BadgeDot key={variant} variant={variant} />
      ))}
    </Badges>
  ),
  'badge-rounded': () => (
    <Badges>
      <Badge shape="rounded" variant="primary">
        <CheckRounded />
        Beta
      </Badge>
      <Badge shape="rounded" size="sm" variant="error">
        <CheckRounded />
        Beta
      </Badge>
    </Badges>
  ),
  'skeleton-text': () => <Skeleton variant="text" />,
  'skeleton-circular': () => <Skeleton variant="circular" />,
  'skeleton-rectangular': () => <Skeleton variant="rectangular" />,
  'skeleton-rounded': () => <Skeleton />,
  'skeleton-early': () => <Skeleton variant="text" />,
  'skeleton-late': () => <Skeleton variant="text" />,
  'floating-surface-solid': () => (
    <div
      id="surface"
      className={`${floatingSurfaceVariants()} rounded-large m-4 h-15 w-38`}
    />
  ),
  'floating-surface-glass': () => (
    <div
      id="surface"
      className={`${floatingSurfaceVariants({ surface: 'glass' })} rounded-large m-4 h-15 w-38`}
    />
  ),
  'glass-control-group': () => (
    <GlassControlGroup>
      <Block />
      <Block />
    </GlassControlGroup>
  ),
  'card-basic': () => <ExampleCard />,
  'card-raised': () => <ExampleCard variant="raised" />,
  'card-outline': () => <ExampleCard variant="outline" />,
  'card-divider': () => <ExampleCard variant="outline" divider />,
  'alert-tonal': () => <Alerts variant="tonal" />,
  'alert-outline': () => <Alerts variant="outline" />,
  'alert-action': () => (
    <Alert className="w-full">
      <AlertContent>
        <AlertTitle>System proxy</AlertTitle>
        <AlertDescription>The port is taken</AlertDescription>
      </AlertContent>
      <AlertAction>
        <Block />
      </AlertAction>
    </Alert>
  ),
  'empty-state': () => (
    <EmptyState
      className="w-full"
      message="No connections"
      description="The core is not running"
    />
  ),
  'empty-state-compact': () => (
    <EmptyState className="w-full" size="compact" message="No connections">
      <Block />
    </EmptyState>
  ),
  breadcrumb: () => (
    <Breadcrumb className="w-full">
      <BreadcrumbList>
        <BreadcrumbItem>
          <BreadcrumbLink href="#">Settings</BreadcrumbLink>
        </BreadcrumbItem>
        <BreadcrumbSeparator />
        <BreadcrumbItem>
          <BreadcrumbEllipsis />
        </BreadcrumbItem>
        <BreadcrumbSeparator />
        <BreadcrumbItem>
          <BreadcrumbPage>System proxy</BreadcrumbPage>
        </BreadcrumbItem>
      </BreadcrumbList>
    </Breadcrumb>
  ),
  'storage-bar': () => (
    <StorageBar className="w-full">
      <StorageBarTrack>
        {SEGMENTS.map(({ tone, value }) => (
          <StorageBarSegment key={tone} tone={tone} value={value} />
        ))}
      </StorageBarTrack>
      <StorageBarLegend>
        {SEGMENTS.map(({ tone }) => (
          <StorageBarLegendItem key={tone} tone={tone}>
            <StorageBarLegendLabel>Core</StorageBarLegendLabel>
            <StorageBarLegendValue>Small</StorageBarLegendValue>
          </StorageBarLegendItem>
        ))}
      </StorageBarLegend>
    </StorageBar>
  ),
  'highlight-text': () => (
    <HighlightText searchText="prox" className="text-on-surface">
      Proxy groups
    </HighlightText>
  ),
  'text-marquee-short': () => (
    <TextMarquee className="text-on-surface w-full">System proxy</TextMarquee>
  ),
  'text-marquee': () => (
    <TextMarquee className="text-on-surface w-full">System proxy</TextMarquee>
  ),
  'text-marquee-moved': () => (
    <TextMarquee className="text-on-surface w-full">System proxy</TextMarquee>
  ),
  'text-marquee-fade': () => (
    <TextMarquee className="text-on-surface w-full" fadeEdges>
      System proxy
    </TextMarquee>
  ),
  'material-shape': () => <MaterialShape className="bg-primary size-16" />,
  'material-shape-soft': () => (
    <MaterialShape active={false} className="bg-primary size-16" />
  ),
  'material-shape-square': () => (
    <MaterialShape
      active={false}
      inactiveSquare
      className="bg-primary size-16"
    />
  ),
  'material-shape-petals': () => (
    <MaterialShape petals={9} depth={5} className="bg-primary size-16" />
  ),
  'item-action': ({ disabled }) => (
    <ItemAction
      leading={<CheckRounded />}
      title="System proxy"
      description="The port is taken"
      value="7890"
      disabled={disabled}
    />
  ),
  'item-action-selected': () => (
    <ItemAction selected title="System proxy" showChevron={false} />
  ),
  'item-action-destructive': () => (
    <ItemAction
      destructive
      leading={<CheckRounded />}
      leadingVariant="tonal"
      title="System proxy"
      description="The port is taken"
    />
  ),
  'item-switch': ({ disabled }) => (
    <ItemSwitch
      defaultChecked
      leading={<CheckRounded />}
      leadingVariant="tonal"
      title="System proxy"
      disabled={disabled}
    />
  ),
  'item-split-switch': ({ disabled }) => (
    <ItemSplitSwitch
      defaultChecked
      leading={<CheckRounded />}
      title="System proxy"
      value="7890"
      disabled={disabled}
    />
  ),
  'item-split-switch-off': () => <ItemSplitSwitch title="System proxy" />,
  'item-group': () => (
    <ItemSection id="section" className="w-full">
      <ItemSectionHeader>
        <ItemSectionTitle>System proxy</ItemSectionTitle>
      </ItemSectionHeader>
      <ItemSectionDescription>The port is taken</ItemSectionDescription>
      <ItemGroup>
        {[1, 2, 3].map((index) => (
          <Item key={index}>
            <ItemLeading>
              <CheckRounded />
            </ItemLeading>
            <ItemContent>
              <ItemTitle>System proxy</ItemTitle>
              <ItemDescription>The port is taken</ItemDescription>
            </ItemContent>
            <ItemValue>7890</ItemValue>
          </Item>
        ))}
      </ItemGroup>
    </ItemSection>
  ),
  'button-flat': (props) => (
    <Button variant="flat" {...props}>
      Save
    </Button>
  ),
  'button-tonal': (props) => (
    <Button variant="tonal" {...props}>
      Save
    </Button>
  ),
  'button-fab': (props) => (
    <Button variant="fab" {...props}>
      Save
    </Button>
  ),
  'button-raised': (props) => (
    <Button variant="raised" {...props}>
      Save
    </Button>
  ),
  'button-stroked': (props) => (
    <Button variant="stroked" {...props}>
      Save
    </Button>
  ),
  'button-basic': (props) => (
    <Button variant="basic" {...props}>
      Save
    </Button>
  ),
  'button-glass': (props) => (
    <Button variant="glass" {...props}>
      Save
    </Button>
  ),
  'button-icon': () => (
    <Button variant="tonal">
      <CheckRounded className="size-4" />
      Save
    </Button>
  ),
  'button-extra-small': () => (
    <Button variant="tonal" size="xs">
      Save
    </Button>
  ),
  'button-medium': () => (
    <Button variant="tonal" size="md">
      Core
    </Button>
  ),
  'button-large': () => (
    <Button variant="tonal" size="lg">
      Save
    </Button>
  ),
  'button-extra-large': () => (
    <Button variant="tonal" size="xl">
      Filter
    </Button>
  ),
  'button-square': () => (
    <Button variant="tonal" shape="square">
      Save
    </Button>
  ),
  'button-checked': () => (
    <Button variant="tonal" size="md" selected>
      Core
    </Button>
  ),
  'button-pressed': () => <Button variant="tonal">Save</Button>,
  'button-loading': () => (
    <Button variant="tonal" loading>
      Save
    </Button>
  ),
  // The classes of `AlertDialogAction`, which needs a dialog around it.
  'button-destructive': () => (
    <Badges columns="auto-cols-[96px]">
      <Button variant="flat" className="bg-error text-on-error">
        Save
      </Button>
      <Button
        variant="tonal"
        className="bg-error-container text-on-error-container"
      >
        Save
      </Button>
      <Button variant="stroked" className="border-error text-error">
        Save
      </Button>
      <Button variant="basic" className="text-error">
        Save
      </Button>
    </Badges>
  ),
  // The size and color that most of them have, among them those in a
  // `GlassControlGroup`.
  'icon-button': ({ disabled }) => (
    <Button
      icon
      className={`size-9 ${disabled ? '' : 'text-on-surface-variant'}`}
      disabled={disabled}
    >
      <CheckRounded className="size-5" />
    </Button>
  ),
  'icon-button-sizes': () => (
    <Plate>
      <div className="flex items-center gap-2">
        <Button icon variant="tonal" size="xs">
          <CheckRounded className="size-4" />
        </Button>
        <Button icon variant="tonal">
          <CheckRounded className="size-5" />
        </Button>
        <Button icon variant="fab">
          <CheckRounded className="size-6" />
        </Button>
        <Button icon variant="tonal" size="md">
          <CheckRounded className="size-6" />
        </Button>
        <Button icon variant="tonal" size="lg">
          <CheckRounded className="size-8" />
        </Button>
        <Button icon variant="tonal" size="xl">
          <CheckRounded className="size-10" />
        </Button>
      </div>
    </Plate>
  ),
  'button-compact': () => (
    <GlassControlGroup>
      <Button variant="glass">
        <CheckRounded className="size-4" />
        Save
      </Button>
      <Button variant="glass" icon className="text-on-surface-variant size-9">
        <CheckRounded className="size-5" />
      </Button>
    </GlassControlGroup>
  ),
  'button-group': (props) => (
    <ConnectedButtonGroup type="single" defaultValue="Run" {...props}>
      <ConnectedButtonGroupItem value="Apply">Apply</ConnectedButtonGroupItem>
      <ConnectedButtonGroupItem value="Run">Run</ConnectedButtonGroupItem>
      <ConnectedButtonGroupItem value="Sort">Sort</ConnectedButtonGroupItem>
    </ConnectedButtonGroup>
  ),
  'button-group-square': (props) => (
    <ConnectedButtonGroup
      type="multiple"
      size="xs"
      shape="square"
      color="primary"
      defaultValue={['Run']}
      {...props}
    >
      <ConnectedButtonGroupItem value="Sort">Sort</ConnectedButtonGroupItem>
      <ConnectedButtonGroupItem value="Filter">Filter</ConnectedButtonGroupItem>
      <ConnectedButtonGroupItem value="Run">Run</ConnectedButtonGroupItem>
    </ConnectedButtonGroup>
  ),
  'button-group-medium': (props) => (
    <ConnectedButtonGroup
      type="single"
      size="md"
      shape="square"
      defaultValue="Run"
      {...props}
    >
      <ConnectedButtonGroupItem value="Sort">Sort</ConnectedButtonGroupItem>
      <ConnectedButtonGroupItem value="Run">Run</ConnectedButtonGroupItem>
      <ConnectedButtonGroupItem value="Group">Group</ConnectedButtonGroupItem>
    </ConnectedButtonGroup>
  ),
  'standard-button-group': ({ disabled }) => (
    <StandardButtonGroup>
      <StandardButtonGroupItem variant="flat" disabled={disabled}>
        Apply
      </StandardButtonGroupItem>
      <StandardButtonGroupItem selected disabled={disabled}>
        Run
      </StandardButtonGroupItem>
      <StandardButtonGroupItem icon disabled={disabled}>
        <CheckRounded className="size-5" />
      </StandardButtonGroupItem>
    </StandardButtonGroup>
  ),
  'segmented-button': (props) => (
    <SegmentedButton variant="filled" defaultValue="Run" {...props}>
      <SegmentedButtonItem value="Apply">Apply</SegmentedButtonItem>
      <SegmentedButtonItem value="Run">Run</SegmentedButtonItem>
      <SegmentedButtonItem value="Sort">Sort</SegmentedButtonItem>
    </SegmentedButton>
  ),
  'segmented-button-tabs': (props) => (
    <SegmentedButton variant="tabs" defaultValue="Run" {...props}>
      <SegmentedButtonItem value="Apply">Apply</SegmentedButtonItem>
      <SegmentedButtonItem value="Run">Run</SegmentedButtonItem>
      <SegmentedButtonItem value="Sort">Sort</SegmentedButtonItem>
    </SegmentedButton>
  ),
  'segmented-button-glass': (props) => (
    <SegmentedButton variant="glass" defaultValue="Run" {...props}>
      <SegmentedButtonItem value="Apply">Apply</SegmentedButtonItem>
      <SegmentedButtonItem value="Run">Run</SegmentedButtonItem>
      <SegmentedButtonItem value="Sort">Sort</SegmentedButtonItem>
    </SegmentedButton>
  ),
  'filter-chip': (props) => <FilterChip {...props}>Apply</FilterChip>,
  'filter-chip-on': (props) => (
    <FilterChip defaultPressed {...props}>
      Apply
    </FilterChip>
  ),
  'assist-chip': (props) => (
    <AssistChip variant="outlined" leading={<CheckRounded />} {...props}>
      Apply
    </AssistChip>
  ),
  'assist-chip-elevated': (props) => (
    <AssistChip variant="elevated" leading={<CheckRounded />} {...props}>
      Apply
    </AssistChip>
  ),
  'suggestion-chip': (props) => (
    <SuggestionChip {...props}>Apply</SuggestionChip>
  ),
  'input-chip': (props) => (
    <InputChip leading={<CheckRounded />} selected {...props}>
      Apply
    </InputChip>
  ),
  'input-chip-removable': (props) => (
    <InputChip leading={<CheckRounded />} onRemove={() => {}} {...props}>
      Apply
    </InputChip>
  ),
  'floating-toolbar': ({ disabled }) => (
    <FloatingToolbar>
      <FloatingToolbarButton active icon disabled={disabled}>
        <CheckRounded className="size-5" />
      </FloatingToolbarButton>
      <FloatingToolbarSeparator />
      <FloatingToolbarButton icon disabled={disabled}>
        <CheckRounded className="size-5" />
      </FloatingToolbarButton>
      <FloatingToolbarButton disabled={disabled}>Sort</FloatingToolbarButton>
    </FloatingToolbar>
  ),
  'floating-toolbar-vibrant': ({ disabled }) => (
    <FloatingToolbar variant="vibrant">
      <FloatingToolbarButton active icon disabled={disabled}>
        <CheckRounded className="size-5" />
      </FloatingToolbarButton>
      <FloatingToolbarSeparator />
      <FloatingToolbarButton icon disabled={disabled}>
        <CheckRounded className="size-5" />
      </FloatingToolbarButton>
      <FloatingToolbarButton disabled={disabled}>Sort</FloatingToolbarButton>
    </FloatingToolbar>
  ),
  'floating-toolbar-vertical': ({ disabled }) => (
    <FloatingToolbar orientation="vertical">
      <FloatingToolbarButton active icon disabled={disabled}>
        <CheckRounded className="size-5" />
      </FloatingToolbarButton>
      <FloatingToolbarSeparator />
      <FloatingToolbarButton icon disabled={disabled}>
        <CheckRounded className="size-5" />
      </FloatingToolbarButton>
      <FloatingToolbarButton disabled={disabled}>Sort</FloatingToolbarButton>
    </FloatingToolbar>
  ),
  'copy-button': (props) => <CopyButton value="Apply" {...props} />,
  'copy-button-text': () => (
    <CopyButton value="Apply" variant="tonal" size="xs">
      Filter
    </CopyButton>
  ),
  'action-swap-text': () => (
    <ActionSwapText value="Apply" className="text-on-surface text-sm" />
  ),
  'notice-card': () => (
    <div className="w-[360px]">
      <NoticeCard
        tone="error"
        icon={<CheckRounded className="size-5" />}
        title="Update failed"
        meta="Update"
        body="The network did not answer."
        count={3}
        closeLabel="Close"
        onClose={() => {}}
        secondaryAction={
          <Button size="xs" variant="basic">
            Filter
          </Button>
        }
        primaryAction={
          <Button size="xs" variant="flat">
            Sort
          </Button>
        }
      />
    </div>
  ),
  'notice-stack': () => (
    <div className="w-[360px]">
      <NoticeStack>
        {(['warning', 'info', 'success'] as const).map((tone) => (
          <NoticeCard
            key={tone}
            tone={tone}
            icon={<CheckRounded className="size-5" />}
            title="Update"
            closeLabel="Close"
            onClose={() => {}}
          />
        ))}
      </NoticeStack>
    </div>
  ),
  'code-block': () => (
    <CodeBlock
      header="config.yaml"
      code={'port: 7890\n  mode: rule'}
      style={SANS}
      className="w-full"
    />
  ),
  'code-block-outlined': () => (
    <CodeBlock
      variant="outlined"
      code={'port: 7890\n  mode: rule'}
      style={SANS}
      className="w-full"
    />
  ),
  'inline-code': () => (
    <span className="text-base" style={SANS}>
      <InlineCode>Apply</InlineCode>
    </span>
  ),
  'action-swap': () => (
    <ActionSwap contentKey="a" className="w-10">
      <div className="bg-primary h-9" />
    </ActionSwap>
  ),
  'chip-group': () => (
    <ChipGroup className="w-40">
      <FilterChip>Apply</FilterChip>
      <FilterChip>Run</FilterChip>
      <FilterChip>Sort</FilterChip>
    </ChipGroup>
  ),
  'floating-toolbar-container': () => (
    <FloatingToolbarContainer>
      <FloatingToolbar>
        <FloatingToolbarButton>Sort</FloatingToolbarButton>
      </FloatingToolbar>
      <Button variant="fab" icon>
        <CheckRounded className="size-6" />
      </Button>
    </FloatingToolbarContainer>
  ),
  'checkbox-on': (props) => <Checkbox defaultChecked {...props} />,
  'checkbox-off': (props) => <Checkbox {...props} />,
  'checkbox-text': () => (
    <div id="plate" className="flex items-center gap-3">
      <Checkbox defaultChecked />
      <Label>Apply</Label>
    </div>
  ),
  'radio-group': (props) => (
    <RadioGroup defaultValue="Run" className="w-full" {...props}>
      {(['Apply', 'Run', 'Sort'] as const).map((name) => (
        <div key={name} className="flex min-h-10 items-center gap-3">
          <RadioGroupItem value={name} />
          <Label className={props.disabled ? 'opacity-38' : undefined}>
            {name}
          </Label>
        </div>
      ))}
    </RadioGroup>
  ),
  'radio-group-horizontal': () => (
    <RadioGroup
      defaultValue="Run"
      orientation="horizontal"
      className="w-full gap-x-6"
    >
      {(['Apply', 'Run', 'Sort'] as const).map((name) => (
        <div key={name} className="flex min-h-10 items-center gap-3">
          <RadioGroupItem value={name} />
          <Label>{name}</Label>
        </div>
      ))}
    </RadioGroup>
  ),
  'radio-cards': (props) => (
    <RadioGroup defaultValue="Apply" className="w-full" {...props}>
      <RadioCard
        value="Apply"
        icon={<CheckRounded className="size-5" />}
        title="Apply"
        description="Core"
      />
      <RadioCard value="Run" title="Run" trailing={<Block />} />
    </RadioGroup>
  ),
  field: (props) => (
    <Field className="w-full" invalid={!props.disabled} required {...props}>
      <FieldLabel>Apply</FieldLabel>
      <Input defaultValue="Core" />
      <FieldDescription>Filter</FieldDescription>
      <FieldError>Sort</FieldError>
    </Field>
  ),
  'field-control': () => (
    <FieldControl className="w-full">
      <Checkbox />
      <Label>Apply</Label>
    </FieldControl>
  ),
  input: (props) => <Input label="Apply" placeholder="Core" {...props} />,
  'input-value': (props) => (
    <Input label="Apply" defaultValue="Core" {...props} />
  ),
  'input-plain': (props) => <Input placeholder="Core" {...props} />,
  'input-invalid': (props) => (
    <Input label="Apply" defaultValue="Core" aria-invalid {...props} />
  ),
  'input-filled': (props) => (
    <Input variant="filled" label="Apply" placeholder="Core" {...props} />
  ),
  'input-filled-value': (props) => (
    <Input variant="filled" label="Apply" defaultValue="Core" {...props} />
  ),
  'input-filled-plain': (props) => (
    <Input variant="filled" placeholder="Core" {...props} />
  ),
  'input-filled-invalid': (props) => (
    <Input
      variant="filled"
      label="Apply"
      defaultValue="Core"
      aria-invalid
      {...props}
    />
  ),
  'input-underlined': (props) => (
    <Input variant="underlined" label="Apply" placeholder="Core" {...props} />
  ),
  'input-underlined-value': (props) => (
    <Input variant="underlined" label="Apply" defaultValue="Core" {...props} />
  ),
  'input-underlined-plain': (props) => (
    <Input variant="underlined" placeholder="Core" {...props} />
  ),
  'input-underlined-invalid': (props) => (
    <Input
      variant="underlined"
      label="Apply"
      defaultValue="Core"
      aria-invalid
      {...props}
    />
  ),
  'input-adornments': (props) => (
    <Input
      label="Apply"
      placeholder="Core"
      startAdornment={<CheckRounded className="size-5" />}
      endAdornment="Sort"
      {...props}
    />
  ),
  'password-input': (props) => (
    <PasswordInput label="Apply" defaultValue="Core" {...props} />
  ),
  'password-input-revealed': (props) => (
    <PasswordInput
      label="Apply"
      defaultValue="Core"
      defaultVisible
      {...props}
    />
  ),
  'numeric-input': (props) => (
    <NumericInput label="Port" value={7890} {...props} />
  ),
  textarea: (props) => <Textarea label="Apply" placeholder="Core" {...props} />,
  'textarea-value': (props) => (
    <Textarea label="Apply" defaultValue={'Core\nSmall'} {...props} />
  ),
  'textarea-filled': (props) => (
    <Textarea variant="filled" label="Apply" defaultValue="Core" {...props} />
  ),
  'textarea-underlined': (props) => (
    <Textarea
      variant="underlined"
      label="Apply"
      defaultValue="Core"
      {...props}
    />
  ),
  'textarea-plain': (props) => <Textarea placeholder="Core" {...props} />,
  'search-field': (props) => (
    <SearchField
      className="w-full"
      value=""
      placeholder="Core"
      clearLabel="Clear"
      onValueChange={() => {}}
      {...props}
    />
  ),
  'search-field-value': (props) => (
    <SearchField
      className="w-full"
      value="Core"
      clearLabel="Clear"
      onValueChange={() => {}}
      {...props}
    />
  ),
  'search-field-glass': () => (
    <SearchField
      className="w-full"
      variant="glass"
      value="Core"
      clearLabel="Clear"
      onValueChange={() => {}}
    />
  ),
  'number-stepper': (props) => (
    <div className="w-full">
      <NumberStepper
        label="Core"
        value={42}
        min={0}
        max={100}
        decrementLabel="Decrease"
        incrementLabel="Increase"
        onChange={() => {}}
        {...props}
      />
    </div>
  ),
  'number-stepper-filled': (props) => (
    <div className="w-full">
      <NumberStepper
        variant="filled"
        label="Core"
        value={42}
        min={0}
        max={100}
        decrementLabel="Decrease"
        incrementLabel="Increase"
        onChange={() => {}}
        {...props}
      />
    </div>
  ),
  'number-stepper-tonal': (props) => (
    <div className="w-full">
      <NumberStepper
        variant="tonal"
        label="Core"
        value={42}
        min={0}
        max={100}
        decrementLabel="Decrease"
        incrementLabel="Increase"
        onChange={() => {}}
        {...props}
      />
    </div>
  ),
  'number-stepper-inline': (props) => (
    <div className="w-full">
      <NumberStepper
        layout="inline"
        label="Core"
        value={42}
        min={0}
        max={100}
        decrementLabel="Decrease"
        incrementLabel="Increase"
        onChange={() => {}}
        {...props}
      />
    </div>
  ),
  accordion: ({ disabled }) => (
    <Accordion defaultValue="run" className="w-full">
      <AccordionItem value="apply">
        <AccordionTrigger disabled={disabled}>Core</AccordionTrigger>
        <AccordionContent>Sort</AccordionContent>
      </AccordionItem>
      <AccordionItem value="run">
        <AccordionTrigger disabled={disabled}>Pause</AccordionTrigger>
        <AccordionContent>
          <div className="bg-primary h-9 w-full" />
          <div className="bg-primary h-9 w-full" />
        </AccordionContent>
      </AccordionItem>
    </Accordion>
  ),
  collapsible: ({ disabled }) => (
    <Collapsible className="w-full" defaultOpen disabled={disabled}>
      <CollapsibleTrigger>
        <span className="text-sm font-medium">Apply</span>
        <ExpandMoreRounded className="text-on-surface-variant size-5 rotate-180" />
      </CollapsibleTrigger>
      <CollapsibleContent>
        <div className="bg-primary h-9 w-full" />
      </CollapsibleContent>
    </Collapsible>
  ),
  'collapsible-content': () => (
    <Collapsible className="w-full" defaultOpen>
      <ExpandMoreRounded className="text-on-surface-variant size-6 rotate-180" />
      <CollapsibleContent>
        <div className="bg-primary h-9 w-full" />
      </CollapsibleContent>
    </Collapsible>
  ),
  'animated-tabs': () => (
    <AnimatedTabs className="w-full" defaultTab="run">
      <AnimatedTabsItem value="apply">Apply</AnimatedTabsItem>
      <AnimatedTabsItem value="run">Apply</AnimatedTabsItem>
      <AnimatedTabsItem value="sort">Apply</AnimatedTabsItem>
    </AnimatedTabs>
  ),
  'animated-tabs-small': () => (
    <AnimatedTabs className="w-full" size="sm" defaultTab="run">
      <AnimatedTabsItem value="apply">Apply</AnimatedTabsItem>
      <AnimatedTabsItem value="run">Apply</AnimatedTabsItem>
      <AnimatedTabsItem value="sort">Apply</AnimatedTabsItem>
    </AnimatedTabs>
  ),
  'animated-tabs-large': () => (
    <AnimatedTabs className="w-full" size="lg" defaultTab="run">
      <AnimatedTabsItem value="apply">Apply</AnimatedTabsItem>
      <AnimatedTabsItem value="run">Apply</AnimatedTabsItem>
      <AnimatedTabsItem value="sort">Apply</AnimatedTabsItem>
    </AnimatedTabs>
  ),
  'animated-tabs-segment': () => (
    <AnimatedTabs className="w-full" variant="segment" defaultTab="run">
      <AnimatedTabsItem value="apply">Apply</AnimatedTabsItem>
      <AnimatedTabsItem value="run">Apply</AnimatedTabsItem>
      <AnimatedTabsItem value="sort">Apply</AnimatedTabsItem>
    </AnimatedTabs>
  ),
  'animated-tabs-selected': () => (
    <AnimatedTabs className="w-full" variant="segment" defaultTab="apply">
      <AnimatedTabsItem value="apply">Apply</AnimatedTabsItem>
      <AnimatedTabsItem value="run">Apply</AnimatedTabsItem>
      <AnimatedTabsItem value="sort">Apply</AnimatedTabsItem>
    </AnimatedTabs>
  ),
  'bottom-navigation': () => (
    <BottomNavigationBar defaultValue="run">
      <BottomNavigationItem
        value="apply"
        icon={<CheckRounded className="size-6" />}
      >
        Filter
      </BottomNavigationItem>
      <BottomNavigationItem
        value="run"
        icon={<CheckRounded className="size-6" />}
        badge={42}
      >
        Sort
      </BottomNavigationItem>
      <BottomNavigationItem
        value="sort"
        icon={<CheckRounded className="size-6" />}
        badge
      >
        Filter
      </BottomNavigationItem>
      <BottomNavigationItem
        value="save"
        icon={<CheckRounded className="size-6" />}
        disabled
      >
        Sort
      </BottomNavigationItem>
    </BottomNavigationBar>
  ),
  'navigation-list': ({ disabled }) => (
    <NavigationList className="w-full">
      <NavigationListGroup
        label="Apply"
        action={
          <Button icon aria-label="Add">
            <CheckRounded className="size-5" />
          </Button>
        }
      >
        <NavigationListItem active={false} disabled={disabled}>
          <NavigationListItemIcon color="blue">
            <CheckRounded />
          </NavigationListItemIcon>
          <NavigationListItemText headline="Run" supporting="Filter" />
          <NavigationListItemTrailing>
            <div className="bg-primary h-9 w-10" />
          </NavigationListItemTrailing>
        </NavigationListItem>
        <NavigationListItem active disabled={disabled}>
          <NavigationListItemIcon color="red">
            <CheckRounded />
          </NavigationListItemIcon>
          <NavigationListItemText headline="Sort" supporting="Filter" />
        </NavigationListItem>
        <NavigationListItem active={false} disabled={disabled}>
          <NavigationListItemIcon color="neutral">
            <CheckRounded />
          </NavigationListItemIcon>
          <NavigationListItemText headline="Save" supporting="Filter" />
        </NavigationListItem>
      </NavigationListGroup>
    </NavigationList>
  ),
  'navigation-list-item': () => (
    <NavigationListItem active={false}>
      <NavigationListItemIcon color="green">
        <CheckRounded />
      </NavigationListItemIcon>
      <NavigationListItemText headline="Run" supporting="Filter" />
    </NavigationListItem>
  ),
  'navigation-sidebar': () => (
    <SidebarProvider defaultOpen>
      <div className="flex h-[300px]">
        <NavigationSidebar>
          <NavigationSidebarContent>
            <NavigationSidebarItem active icon={<CheckRounded />}>
              Apply
            </NavigationSidebarItem>
            <NavigationSidebarItem active={false} icon={<CheckRounded />}>
              Run
            </NavigationSidebarItem>
          </NavigationSidebarContent>
          <NavigationSidebarToggle>Save</NavigationSidebarToggle>
        </NavigationSidebar>
      </div>
    </SidebarProvider>
  ),
  'navigation-sidebar-closed': () => (
    <SidebarProvider>
      <div className="flex h-[300px]">
        <NavigationSidebar>
          <NavigationSidebarContent>
            <NavigationSidebarItem active icon={<CheckRounded />}>
              Filter
            </NavigationSidebarItem>
            <NavigationSidebarItem active={false} icon={<CheckRounded />}>
              Sort
            </NavigationSidebarItem>
          </NavigationSidebarContent>
          <NavigationSidebarToggle>Save</NavigationSidebarToggle>
        </NavigationSidebar>
      </div>
    </SidebarProvider>
  ),
  'slider-sidebar-toggle': () => (
    <SidebarProvider>
      <SidebarToggleButton />
    </SidebarProvider>
  ),
  'slider-sidebar': () => (
    <SidebarProvider defaultOpen>
      <div id="plate" className="flex h-[100px] w-full">
        <SliderSidebar>
          <SidebarLabelItem className="inline-block leading-6">Core</SidebarLabelItem>
        </SliderSidebar>
      </div>
    </SidebarProvider>
  ),
  'app-bar': () => (
    <AppBar>
      <AppBarLeading>
        <Button icon aria-label="Back">
          <CheckRounded className="size-5" />
        </Button>
      </AppBarLeading>
      <AppBarTitle>Pause</AppBarTitle>
      <AppBarActions>
        <div className="bg-primary h-9 w-10" />
        <div className="bg-primary h-9 w-10" />
      </AppBarActions>
    </AppBar>
  ),
  'app-bar-scrolled': () => (
    <AppBar scrolled>
      <AppBarLeading>
        <Button icon aria-label="Back">
          <CheckRounded className="size-5" />
        </Button>
      </AppBarLeading>
      <AppBarTitle>Pause</AppBarTitle>
      <AppBarActions>
        <div className="bg-primary h-9 w-10" />
        <div className="bg-primary h-9 w-10" />
      </AppBarActions>
    </AppBar>
  ),
  'app-bar-glass': () => (
    <AppBar scrolled surface="glass">
      <AppBarLeading>
        <Button icon aria-label="Back">
          <CheckRounded className="size-5" />
        </Button>
      </AppBarLeading>
      <AppBarTitle>Pause</AppBarTitle>
      <AppBarActions>
        <div className="bg-primary h-9 w-10" />
        <div className="bg-primary h-9 w-10" />
      </AppBarActions>
    </AppBar>
  ),
  'app-bar-medium': () => (
    <AppBar variant="medium">
      <AppBarLeading>
        <Button icon aria-label="Back">
          <CheckRounded className="size-5" />
        </Button>
      </AppBarLeading>
      <AppBarTitle>Pause</AppBarTitle>
      <AppBarActions>
        <div className="bg-primary h-9 w-10" />
        <div className="bg-primary h-9 w-10" />
      </AppBarActions>
      <AppBarExpandedTitle>Pause</AppBarExpandedTitle>
    </AppBar>
  ),
  'app-bar-large': () => (
    <AppBar variant="large">
      <AppBarLeading>
        <Button icon aria-label="Back">
          <CheckRounded className="size-5" />
        </Button>
      </AppBarLeading>
      <AppBarTitle>Pause</AppBarTitle>
      <AppBarActions>
        <div className="bg-primary h-9 w-10" />
        <div className="bg-primary h-9 w-10" />
      </AppBarActions>
      <AppBarExpandedTitle>Pause</AppBarExpandedTitle>
    </AppBar>
  ),
  'app-bar-large-scrolled': () => (
    <AppBar variant="large" scrolled>
      <AppBarLeading>
        <Button icon aria-label="Back">
          <CheckRounded className="size-5" />
        </Button>
      </AppBarLeading>
      <AppBarTitle>Pause</AppBarTitle>
      <AppBarActions>
        <div className="bg-primary h-9 w-10" />
        <div className="bg-primary h-9 w-10" />
      </AppBarActions>
      <AppBarExpandedTitle>Pause</AppBarExpandedTitle>
    </AppBar>
  ),
  'scroll-area-fade': () => (
    <ScrollArea fade="vertical" className="h-[100px] w-full">
      <div className="bg-primary h-[300px] w-full" />
    </ScrollArea>
  ),
  sidebar: () => (
    <Sidebar className="h-[100px] w-full">
      <SidebarContent>
        <div className="bg-primary h-9 w-full" />
      </SidebarContent>
      <div className="bg-secondary h-full flex-1" />
    </Sidebar>
  ),
}
