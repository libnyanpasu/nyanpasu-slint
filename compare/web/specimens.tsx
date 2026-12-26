// The web side of `../specimens.json`. The Slint side is
// `crates/nyanpasu-material-compare/ui/specimens.slint`.
import type { ComponentProps, FC, ReactNode } from 'react'
import CheckRounded from '~icons/material-symbols/check-rounded'
import {
  Alert,
  AlertAction,
  AlertContent,
  AlertDescription,
  AlertTitle,
  Badge,
  BadgeDot,
  Card,
  CardContent,
  CardFooter,
  CardHeader,
  CircularProgress,
  EmptyState,
  floatingSurfaceVariants,
  GlassControlGroup,
  Kbd,
  LinearProgress,
  Separator,
  Skeleton,
  Slider,
  Switch,
  SwitchItem,
} from '@nyanpasu/ui'

const VARIANTS = [
  'neutral',
  'primary',
  'secondary',
  'tertiary',
  'error',
  'outline',
] as const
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
const Badges: FC<{ children: ReactNode }> = ({ children }) => (
  <div
    id="plate"
    className="bg-surface-container-lowest dark:bg-surface-container grid h-full w-full auto-cols-[80px] grid-flow-col items-center justify-items-start p-2"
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
  'circular-progress-wavy': () => <CircularProgress value={60} variant="wavy" />,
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
}
