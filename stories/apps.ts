// The marks of the apps, as they give them to the common parts.
export const apps = {
  Notes: {
    view: '48 44 106 110', dot: [138, 58] as [number, number],
    path: 'M112 52H70a14 14 0 0 0-14 14V132a14 14 0 0 0 14 14H122L144 124V86M144 124H128a6 6 0 0 0-6 6V146',
    sign: { view: '42 42 116 116', path: 'M144 66V66a14 14 0 0 0-14-14H70a14 14 0 0 0-14 14V132a14 14 0 0 0 14 14H122L144 124V66M144 124H128a6 6 0 0 0-6 6V146', line: 16 },
  },
  Safe: {
    view: '48 42 114 116', dot: [149, 91] as [number, number],
    path: 'M76 90V74a24 24 0 0 1 48 0V90H70a14 14 0 0 0-14 14V136a14 14 0 0 0 14 14H130a14 14 0 0 0 14-14V117',
    sign: { view: '42 42 116 116', path: 'M76 90V74a24 24 0 0 1 48 0V90H70a14 14 0 0 0-14 14V136a14 14 0 0 0 14 14H130a14 14 0 0 0 14-14V104a14 14 0 0 0-14-14', line: 16 },
  },
  Capture: {
    view: '40 40 120 120', dot: [128, 72] as [number, number],
    path: 'M72 48V128H152M48 72H102M128 98V152',
    sign: { view: '40 40 120 120', path: 'M72 48V128H152M48 72H102M128 98V152', line: 18 },
  },
};
export type App = keyof typeof apps;
export const names = Object.keys(apps) as App[];
