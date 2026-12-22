import type { ButtonHTMLAttributes } from "react";
import { Icon, type IconName } from "./Icon";
import "./Button.css";

type Props = ButtonHTMLAttributes<HTMLButtonElement> & {
  variant?: "primary" | "secondary" | "ghost" | "danger" | "link";
  icon?: IconName;
};

export function Button({
  variant = "secondary",
  icon,
  type = "button",
  className = "",
  children,
  ...rest
}: Props) {
  return (
    <button type={type} className={`button button-${variant} ${className}`} {...rest}>
      {icon && <Icon name={icon} />}
      {children}
    </button>
  );
}
