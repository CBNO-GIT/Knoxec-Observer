// Kleine set componenten in shadcn/ui-stijl, zonder extra afhankelijkheden.
import { cva, type VariantProps } from "class-variance-authority";
import { forwardRef, type ButtonHTMLAttributes, type InputHTMLAttributes, type ReactNode, type SelectHTMLAttributes, type TextareaHTMLAttributes } from "react";
import type { LucideIcon } from "lucide-react";
import { cn } from "../lib/cn";

export const buttonVariants = cva(
  "inline-flex items-center justify-center gap-1.5 whitespace-nowrap rounded-md text-[13px] font-medium transition-colors outline-none focus-visible:ring-2 focus-visible:ring-white/30 disabled:pointer-events-none disabled:opacity-40 [&_svg]:size-3.5 [&_svg]:shrink-0",
  {
    variants: {
      variant: {
        primary: "bg-white text-black hover:bg-white/90",
        outline: "border border-line bg-canvas text-white hover:bg-hover",
        ghost: "text-muted hover:bg-hover hover:text-white",
        danger: "bg-red-600 text-white hover:bg-red-500",
      },
      size: {
        sm: "h-7 px-2.5",
        md: "h-8 px-3",
        icon: "size-8",
      },
    },
    defaultVariants: { variant: "outline", size: "md" },
  },
);

type ButtonProps = ButtonHTMLAttributes<HTMLButtonElement> & VariantProps<typeof buttonVariants>;
export const Button = forwardRef<HTMLButtonElement, ButtonProps>(({ className, variant, size, ...p }, ref) => (
  <button ref={ref} className={cn(buttonVariants({ variant, size }), className)} {...p} />
));

const field = "w-full rounded-md border border-line bg-canvas px-2.5 text-[13px] text-white placeholder:text-faint outline-none transition-colors focus:border-zinc-500 disabled:opacity-50";

export const Input = forwardRef<HTMLInputElement, InputHTMLAttributes<HTMLInputElement>>(({ className, ...p }, ref) => (
  <input ref={ref} className={cn(field, "h-8", className)} {...p} />
));

export const Textarea = forwardRef<HTMLTextAreaElement, TextareaHTMLAttributes<HTMLTextAreaElement>>(({ className, ...p }, ref) => (
  <textarea ref={ref} className={cn(field, "min-h-16 resize-y py-1.5 leading-5", className)} {...p} />
));

export const Select = ({ className, children, ...p }: SelectHTMLAttributes<HTMLSelectElement>) => (
  <select className={cn(field, "h-8 appearance-none bg-[url('data:image/svg+xml;utf8,<svg xmlns=%22http://www.w3.org/2000/svg%22 width=%2212%22 height=%2212%22 fill=%22none%22 stroke=%22%239ca3af%22 stroke-width=%222%22 viewBox=%220 0 24 24%22><path d=%22m6 9 6 6 6-6%22/></svg>')] bg-[length:12px] bg-[right_8px_center] bg-no-repeat pe-7", className)} {...p}>
    {children}
  </select>
);

export const Label = ({ children, hint, className }: { children: ReactNode; hint?: ReactNode; className?: string }) => (
  <div className={cn("mb-1.5 flex items-baseline justify-between gap-2", className)}>
    <span className="text-xs font-medium text-white">{children}</span>
    {hint && <span className="text-xs text-faint">{hint}</span>}
  </div>
);

export const Card = ({ className, children }: { className?: string; children: ReactNode }) => (
  <div className={cn("rounded-lg border border-line bg-panel", className)}>{children}</div>
);

export const CardHeader = ({ title, description, action, icon: Icon }: { title: ReactNode; description?: ReactNode; action?: ReactNode; icon?: LucideIcon }) => (
  <div className="flex items-start justify-between gap-3 border-b border-line px-4 py-3">
    <div className="flex min-w-0 items-start gap-2.5">
      {Icon && <Icon className="mt-0.5 size-4 shrink-0 text-muted" />}
      <div className="min-w-0">
        <div className="text-[13px] font-medium text-white">{title}</div>
        {description && <div className="text-xs text-muted">{description}</div>}
      </div>
    </div>
    {action}
  </div>
);

const badgeVariants = cva("inline-flex items-center gap-1 rounded-full border px-2 py-0.5 text-[11px] font-medium leading-4", {
  variants: {
    tone: {
      neutral: "border-line bg-elevated text-muted",
      success: "border-emerald-900/60 bg-emerald-950/40 text-emerald-400",
      warning: "border-amber-900/60 bg-amber-950/40 text-amber-400",
      danger: "border-red-900/60 bg-red-950/40 text-red-400",
      solid: "border-white bg-white text-black",
    },
  },
  defaultVariants: { tone: "neutral" },
});
export const Badge = ({ tone, className, children }: VariantProps<typeof badgeVariants> & { className?: string; children: ReactNode }) => (
  <span className={cn(badgeVariants({ tone }), className)}>{children}</span>
);

export const Dot = ({ ok }: { ok: boolean }) => <span className={cn("inline-block size-1.5 rounded-full", ok ? "bg-emerald-400" : "bg-amber-400")} />;

export const Kbd = ({ children }: { children: ReactNode }) => (
  <kbd className="pointer-events-none inline-flex h-5 items-center gap-0.5 rounded border border-line bg-elevated px-1.5 font-mono text-[10px] text-muted">{children}</kbd>
);

export const Progress = ({ value, className }: { value: number; className?: string }) => (
  <div className={cn("h-1.5 w-full overflow-hidden rounded-full bg-elevated", className)}>
    <div className="h-full rounded-full bg-white transition-[width] duration-300" style={{ width: `${Math.max(0, Math.min(100, value))}%` }} />
  </div>
);

/** Segmented control met pill-vormige actieve keuze. */
export function Segmented<T extends string>({ value, onChange, options, size = "md" }: {
  value: T;
  onChange: (v: T) => void;
  options: { value: T; label: ReactNode; count?: number }[];
  size?: "sm" | "md";
}) {
  return (
    <div className="inline-flex rounded-full border border-line bg-panel p-0.5">
      {options.map((o) => (
        <button
          key={o.value}
          type="button"
          onClick={() => onChange(o.value)}
          className={cn(
            "inline-flex items-center gap-1.5 rounded-full font-medium transition-colors",
            size === "sm" ? "h-6 px-2.5 text-xs" : "h-7 px-3 text-[13px]",
            value === o.value ? "bg-white text-black" : "text-muted hover:text-white",
          )}
        >
          {o.label}
          {o.count !== undefined && <span className={cn("text-[11px] tabular-nums", value === o.value ? "text-black/60" : "text-faint")}>{o.count}</span>}
        </button>
      ))}
    </div>
  );
}

export const EmptyState = ({ icon: Icon, title, description, action }: { icon: LucideIcon; title: string; description?: ReactNode; action?: ReactNode }) => (
  <div className="flex flex-col items-center justify-center gap-2 px-6 py-12 text-center">
    <div className="mb-1 flex size-10 items-center justify-center rounded-lg border border-line bg-elevated">
      <Icon className="size-4 text-muted" />
    </div>
    <div className="text-[13px] font-medium text-white">{title}</div>
    {description && <div className="max-w-sm text-xs text-muted">{description}</div>}
    {action && <div className="mt-2">{action}</div>}
  </div>
);

export const PageHeader = ({ title, description, actions }: { title: string; description?: ReactNode; actions?: ReactNode }) => (
  <div className="mb-5 flex flex-wrap items-end justify-between gap-3">
    <div>
      <h1 className="text-lg font-semibold tracking-tight text-white">{title}</h1>
      {description && <p className="text-[13px] text-muted">{description}</p>}
    </div>
    {actions && <div className="flex items-center gap-2">{actions}</div>}
  </div>
);

export const Alert = ({ tone = "neutral", icon: Icon, children, className }: { tone?: "neutral" | "warning" | "danger" | "success"; icon?: LucideIcon; children: ReactNode; className?: string }) => (
  <div
    className={cn(
      "flex items-start gap-2 rounded-md border px-3 py-2 text-xs",
      tone === "neutral" && "border-line bg-panel text-muted",
      tone === "warning" && "border-amber-900/60 bg-amber-950/30 text-amber-300",
      tone === "danger" && "border-red-900/60 bg-red-950/30 text-red-300",
      tone === "success" && "border-emerald-900/60 bg-emerald-950/30 text-emerald-300",
      className,
    )}
  >
    {Icon && <Icon className="mt-0.5 size-3.5 shrink-0" />}
    <div className="min-w-0">{children}</div>
  </div>
);
