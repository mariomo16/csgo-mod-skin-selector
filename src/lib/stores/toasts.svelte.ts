export type ToastKind = "info" | "success" | "error" | "warning";

export interface Toast {
  id: number;
  message: string;
  kind: ToastKind;
}

class ToastStore {
  items = $state<Toast[]>([]);
  private nextId = 1;

  push(message: string, kind: ToastKind = "info", duration = 3200): void {
    const id = this.nextId++;
    this.items = [...this.items.slice(-4), { id, message, kind }];
    if (duration > 0) {
      setTimeout(
        () => this.dismiss(id),
        kind === "error" ? Math.max(duration, 6000) : duration,
      );
    }
  }

  success(message: string): void {
    this.push(message, "success");
  }

  error(message: string): void {
    this.push(message, "error");
  }

  warning(message: string): void {
    this.push(message, "warning");
  }

  dismiss(id: number): void {
    this.items = this.items.filter((t) => t.id !== id);
  }
}

export const toasts = new ToastStore();
