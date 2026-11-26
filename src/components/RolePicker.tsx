import { useI18n } from "../i18n";
import { roleOf } from "../roles";
import type { Prefs, RoleId } from "../types";
import { Label, Select } from "./ui";

/** Alle rollen van de gebruiker: hoofdrol + extra rollen. */
export const myRoles = (prefs: Prefs): RoleId[] => [prefs.role, ...prefs.roles.filter((r) => r !== prefs.role)];

/** Keuze "maak als …", alleen zichtbaar als de gebruiker meer dan één rol heeft. */
export default function RolePicker({ prefs, value, onChange, disabled }: { prefs: Prefs; value: RoleId; onChange: (r: RoleId) => void; disabled?: boolean }) {
  const { t, lang } = useI18n();
  const roles = myRoles(prefs);
  if (roles.length < 2) return null;
  return (
    <div>
      <Label>{t("Maak als")}</Label>
      <Select value={value} disabled={disabled} onChange={(e) => onChange(e.target.value as RoleId)}>
        {roles.map((r) => {
          const w = roleOf(r).words[lang];
          return <option key={r} value={r}>{w.label} · {w.output}</option>;
        })}
      </Select>
    </div>
  );
}
