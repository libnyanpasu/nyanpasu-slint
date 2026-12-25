// The web side of `../specimens.json`. The Slint side is
// `crates/nyanpasu-material-compare/ui/specimens.slint`.
import type { FC } from 'react'
import {
  CircularProgress,
  LinearProgress,
  Slider,
  Switch,
  SwitchItem,
} from '@nyanpasu/ui'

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
}
