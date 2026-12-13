export function askToConfirm(dialog: HTMLDialogElement, message: string, yes = "消す"): Promise<boolean> {
  dialog.querySelector<HTMLElement>("[data-testid=confirm-message]")!.textContent = message;
  dialog.querySelector<HTMLElement>("[data-testid=confirm-yes]")!.textContent = yes;
  dialog.returnValue = "";
  return new Promise((resolve) => {
    dialog.addEventListener("close", () => resolve(dialog.returnValue === "yes"), { once: true });
    dialog.showModal();
  });
}
