import {
  ArrowLeft,
  Check,
  Copy,
  Eye,
  EyeOff,
  Info,
  Lock,
  Pencil,
  Plus,
  Search,
  Settings2,
  Trash2,
  TriangleAlert,
  X,
} from "lucide-react";

const icons = {
  search: Search,
  plus: Plus,
  settings: Settings2,
  lock: Lock,
  eye: Eye,
  eyeOff: EyeOff,
  copy: Copy,
  check: Check,
  edit: Pencil,
  trash: Trash2,
  back: ArrowLeft,
  close: X,
  info: Info,
  warning: TriangleAlert,
} as const;

export type IconName = keyof typeof icons;

export function Icon({ name, size = 18 }: { name: IconName; size?: number }) {
  const Glyph = icons[name];
  return <Glyph className="icon" size={size} strokeWidth={1.75} aria-hidden="true" focusable="false" />;
}
