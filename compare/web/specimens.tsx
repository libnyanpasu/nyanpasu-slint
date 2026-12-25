// The web side of `../specimens.json`. The Slint side is
// `crates/nyanpasu-material-compare/ui/specimens.slint`.
import type { FC } from 'react'
import { Slider, Switch, SwitchItem } from '@nyanpasu/ui'

export const specimens: Record<string, FC<{ disabled: boolean }>> = {
  'text-regular': () => <span className="font-normal">System proxy</span>,
  'text-medium': () => <span className="font-medium">System proxy</span>,
  'text-semibold': () => <span className="font-semibold">System proxy</span>,
  'switch-on': (props) => <Switch defaultChecked {...props} />,
  'switch-off': (props) => <Switch {...props} />,
  'switch-item': (props) => <SwitchItem {...props}>System proxy</SwitchItem>,
  'slider-medium': (props) => <Slider defaultValue={40} {...props} />,
  'slider-small': (props) => <Slider defaultValue={40} size="sm" {...props} />,
  'slider-full': (props) => <Slider defaultValue={100} {...props} />,
}
