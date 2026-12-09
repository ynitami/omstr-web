export function askToConfirm(dialog: HTMLDialogElement, message: string): Promise<boolean> {
  dialog.querySelector<HTMLElement>("[data-testid=confirm-message]")!.textContent = message;
  dialog.returnValue = "";
  return new Promise((resolve) => {
    dialog.addEventListener("close", () => resolve(dialog.returnValue === "yes"), { once: true });
    dialog.showModal();
  });
}
