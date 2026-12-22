import { DropdownItem, PanelSectionRow } from "@decky/ui";

interface Props<T extends string> {
  label: string;
  options: Record<T, string>;
  value: T | undefined;
  fallback?: string;
  onChange: (value: T) => void;
}

export function Choice<T extends string>({ label, options, value, fallback, onChange }: Props<T>) {
  return <PanelSectionRow>
    <DropdownItem layout="below" label={label} selectedOption={value} strDefaultLabel={fallback}
      rgOptions={Object.keys(options).map(data => ({ data, label: options[data as T] }))}
      onChange={({ data }) => onChange(data)} />
  </PanelSectionRow>;
}
