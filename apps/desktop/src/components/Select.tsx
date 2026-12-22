import { Select as Base } from "@base-ui/react/select";
import { Icon } from "./Icon";
import "./Select.css";

type Option = { value: string; label: string };
type Props = {
  labelledBy: string;
  options: readonly Option[];
  value: string;
  onChange: (value: string) => void;
};

/** Lista desplegable propia: la de Windows no sigue el tema. Base UI pone el teclado y el foco. */
export function Select({ labelledBy, options, value, onChange }: Props) {
  return (
    <Base.Root items={options} value={value} onValueChange={(next) => next && next !== value && onChange(next)}>
      <Base.Trigger className="select" aria-labelledby={labelledBy}>
        <Base.Value />
        <Base.Icon className="select-arrow">
          <Icon name="down" size={16} />
        </Base.Icon>
      </Base.Trigger>
      <Base.Portal>
        <Base.Positioner className="select-positioner" sideOffset={6} align="end" alignItemWithTrigger={false}>
          <Base.Popup className="select-popup">
            <Base.List>
              {options.map((option) => (
                <Base.Item key={option.value} value={option.value} className="select-item">
                  <Base.ItemText>{option.label}</Base.ItemText>
                  <Base.ItemIndicator className="select-check">
                    <Icon name="check" size={16} />
                  </Base.ItemIndicator>
                </Base.Item>
              ))}
            </Base.List>
          </Base.Popup>
        </Base.Positioner>
      </Base.Portal>
    </Base.Root>
  );
}
