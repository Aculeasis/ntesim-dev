export interface NtesimLosslessJsonApi {
  parseLosslessJson(text: string): unknown;
  stringifyLosslessJson(value: object, space?: number): string;
}

declare global {
  var NtesimLosslessJson: NtesimLosslessJsonApi | undefined;
}
