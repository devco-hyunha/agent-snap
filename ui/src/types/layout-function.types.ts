// layout 함수 타입.
export type FitPanelsFunction = (
  windowWidth: number,
  leftCollapsed: boolean,
  rightCollapsed: boolean,
  leftWidth: number,
  rightWidth: number,
) => { leftWidth: number; rightWidth: number };

export type ClampFunction = (value: number, min: number, max: number) => number;
export type MaxWidthCalculator = (windowWidth: number, oppositeOccupancy: number) => number;
export type DragWidthCalculator = (
  width: number,
  delta: number,
  windowWidth: number,
  oppositeOccupancy: number,
) => number;