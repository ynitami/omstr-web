const DOUBLE_CLICK_MS = 500;
const DOUBLE_CLICK_SLOP_PX = 4;

type LastPress = { time: number; x: number; y: number; count: number };

export class ClickCounter {
  private last: LastPress | null = null;

  count(event: PointerEvent): number {
    const counted = event.detail > 0 ? event.detail : this.countedFromTheLastPress(event);
    this.last = { time: event.timeStamp, x: event.clientX, y: event.clientY, count: counted };
    return counted;
  }

  private countedFromTheLastPress(event: PointerEvent): number {
    const last = this.last;
    if (!last) return 1;
    const soon = event.timeStamp - last.time <= DOUBLE_CLICK_MS;
    const near = Math.hypot(event.clientX - last.x, event.clientY - last.y) <= DOUBLE_CLICK_SLOP_PX;
    return soon && near ? last.count + 1 : 1;
  }
}
