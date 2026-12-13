export interface ConfirmOptions {
  title: string;
  message: string;
  warn?: string;
  confirmLabel?: string;
  cancelLabel?: string;
  danger?: boolean;
}

export interface PromptOptions {
  title: string;
  message?: string;
  placeholder?: string;
  defaultValue?: string;
  confirmLabel?: string;
  maxLength?: number;
  requiredText?: string;
}

interface ConfirmRequest extends ConfirmOptions {
  resolve: (value: boolean) => void;
}

interface PromptRequest extends PromptOptions {
  resolve: (value: string | null) => void;
}

class DialogStore {
  confirmRequest = $state<ConfirmRequest | null>(null);
  promptRequest = $state<PromptRequest | null>(null);

  confirm(options: ConfirmOptions): Promise<boolean> {
    return new Promise((resolve) => {
      this.confirmRequest = { ...options, resolve };
    });
  }

  prompt(options: PromptOptions): Promise<string | null> {
    return new Promise((resolve) => {
      this.promptRequest = { ...options, resolve };
    });
  }

  resolveConfirm(value: boolean): void {
    this.confirmRequest?.resolve(value);
    this.confirmRequest = null;
  }

  resolvePrompt(value: string | null): void {
    this.promptRequest?.resolve(value);
    this.promptRequest = null;
  }
}

export const dialogs = new DialogStore();
