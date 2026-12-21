// Adapted from Rogue Lineage Assist Tool 1.3.7 (MIT). See NOTICE.md.
export type Defaults = {
  cd?: number;
  alt?: number;
  split?: boolean;
  lo?: number;
  hi?: number;
  lo2?: number;
  hi2?: number;
};
export const moves: Record<string, Defaults> = {
  "Abyssal Scream": {
    cd: 15.5,
    alt: 0,
    split: false,
  },
  "Action Surge": {
    cd: 20,
    alt: 0,
    split: false,
  },
  Agility: {},
  "Angel Ray": {
    cd: 20.6,
    alt: 0,
    split: false,
  },
  Armis: {
    lo: 30,
    hi: 60,
    lo2: 70,
    hi2: 85,
  },
  "Axe Kick": {
    cd: 9,
    alt: 0,
    split: false,
  },
  Axe: {
    cd: 0,
    alt: 3,
    split: false,
  },
  "Azure Ignition": {
    cd: 0.5,
    alt: 0,
    split: false,
  },
  Bane: {},
  "Blade Crash": {
    cd: 20,
    alt: 0,
    split: false,
  },
  "Blade Flash": {
    cd: 10,
    alt: 21,
    split: true,
  },
  Bladeflip: {},
  Bloodletter: {
    cd: 15,
    alt: 0,
    split: false,
  },
  Brandish: {
    cd: 11,
    alt: 0,
    split: false,
  },
  "Calm Mind": {
    cd: 45,
    alt: 0,
    split: false,
  },
  Celeritas: {
    lo: 75,
    hi: 95,
    lo2: 75,
    hi2: 95,
  },
  "Chain Pull": {
    cd: 15.6,
    alt: 0,
    split: false,
  },
  Contrarium: {
    lo: 60,
    hi: 100,
    lo2: 70,
    hi2: 85,
  },
  Counterthrow: {
    cd: 18.5,
    alt: 0,
    split: false,
  },
  Dagger: {
    cd: 0,
    alt: 3,
    split: false,
  },
  "Darkflame Burst": {
    cd: 5,
    alt: 0,
    split: false,
  },
  "Deep Sacrifice": {
    cd: 15.5,
    alt: 0,
    split: false,
  },
  "Demon Flip": {
    cd: 8,
    alt: 8,
    split: false,
  },
  "Demon Step": {
    cd: 0.5,
    alt: 0,
    split: false,
  },
  "Dragon Roar": {
    cd: 15,
    alt: 0,
    split: false,
  },
  "Elegant Slash": {
    cd: 10.5,
    alt: 0,
    split: false,
  },
  Enshroud: {},
  "Ethereal Strike": {
    cd: 15.5,
    alt: 0,
    split: false,
  },
  "Fallen Lightning": {
    cd: 5,
    alt: 0,
    split: false,
  },
  Fimbulvetr: {
    lo: 90,
    hi: 98,
    lo2: 75,
    hi2: 90,
  },
  "Flame Charge": {
    cd: 5,
    alt: 0,
    split: false,
  },
  "Flowing Counter": {
    cd: 10,
    alt: 0,
    split: false,
  },
  Fulmineus: {
    lo: 30,
    hi: 40,
    lo2: 0,
    hi2: 0,
    cd: 3,
  },
  Gate: {
    lo: 75,
    hi: 85,
    lo2: 75,
    hi2: 85,
    alt: 6.5,
  },
  Gelidus: {
    lo: 80,
    hi: 95,
    lo2: 80,
    hi2: 100,
    alt: 3,
  },
  Grapple: {
    cd: 7.5,
    alt: 0,
    split: false,
  },
  Greatsword: {
    cd: 0,
    alt: 3,
    split: false,
  },
  Grudge: {
    cd: 16,
    alt: 0,
    split: false,
  },
  Hammer: {
    cd: 0,
    alt: 3,
    split: false,
  },
  Harpoon: {
    cd: 10,
    alt: 0,
    split: false,
  },
  "Health Potion": {},
  Hoppa: {
    lo: 30,
    hi: 60,
    lo2: 50,
    hi2: 60,
  },
  "Hunter's Focus": {
    cd: 30,
    alt: 0,
    split: false,
  },
  Hystericus: {
    lo: 75,
    hi: 85,
    lo2: 10,
    hi2: 50,
  },
  "Ice Charge": {
    cd: 5,
    alt: 0,
    split: false,
  },
  Ignis: {
    lo: 85,
    hi: 95,
    lo2: 50,
    hi2: 60,
  },
  Impale: {
    cd: 15.5,
    alt: 0,
    split: false,
  },
  "Impure Crystals": {
    cd: 5,
    alt: 0,
    split: false,
  },
  Inferi: {
    lo: 1,
    hi: 30,
    lo2: 0,
    hi2: 0,
  },
  Interrogation: {
    cd: 25.5,
    alt: 0,
    split: false,
  },
  "Joyous Dance": {
    cd: 10,
    alt: 0,
    split: false,
  },
  Katana: {
    cd: 0,
    alt: 3,
    split: false,
  },
  "Leg Breaker": {
    cd: 11,
    alt: 0,
    split: false,
  },
  Lethality: {
    cd: 30.5,
    alt: 0,
    split: false,
  },
  "Light Piercer": {
    cd: 9,
    alt: 0,
    split: false,
  },
  "Lightning Drop": {
    cd: 12,
    alt: 0,
    split: false,
  },
  "Lightning Elbow": {
    cd: 10.5,
    alt: 0,
    split: false,
  },
  "Manus Dei": {
    lo: 95,
    hi: 97,
    lo2: 50,
    hi2: 60,
  },
  "Monastic Stance": {
    cd: 42,
    alt: 0,
    split: false,
  },
  "Needle's Eye": {
    cd: 10.5,
    alt: 0,
    split: false,
  },
  Nocere: {
    lo: 70,
    hi: 80,
    lo2: 70,
    hi2: 85,
  },
  "Ocean's Protection": {
    cd: 60,
    alt: 0,
    split: false,
  },
  "Owl Slash": {
    cd: 10.8,
    alt: 0,
    split: false,
  },
  Pavise: {
    cd: 60,
    alt: 0,
    split: false,
  },
  Percutiens: {
    lo: 60,
    hi: 70,
    lo2: 70,
    hi2: 80,
    cd: 5,
  },
  "Pommel Strike": {
    cd: 15.5,
    alt: 0,
    split: false,
  },
  Puncture: {
    cd: 19,
    alt: 0,
    split: false,
  },
  Rapier: {
    cd: 0,
    alt: 3,
    split: false,
  },
  "Rift Dive": {
    cd: 26,
    alt: 0,
    split: false,
  },
  "Rising Dragon": {
    cd: 11.5,
    alt: 0,
    split: false,
  },
  "Sagitta Sol": {
    lo: 50,
    hi: 60,
    lo2: 40,
    hi2: 70,
  },
  Sanguinity: {
    cd: 18.5,
    alt: 0,
    split: false,
  },
  "Scathing Strike": {
    cd: 12.5,
    alt: 0,
    split: false,
  },
  Scrupus: {},
  "Serpent Strike": {
    cd: 15.5,
    alt: 0,
    split: false,
  },
  "Shadow Fan": {
    cd: 10.5,
    alt: 0,
    split: false,
  },
  Shadowrush: {
    cd: 8.7,
    alt: 0,
    split: false,
  },
  "Shoulder Bash": {
    cd: 16,
    alt: 0,
    split: false,
  },
  "Shoulder Throw": {},
  "Snowglobe Chair": {},
  Skewer: {
    cd: 12,
    alt: 0,
    split: false,
  },
  Smite: {
    cd: 15.5,
    alt: 0,
    split: false,
  },
  Snarvindur: {
    lo: 55,
    hi: 75,
    lo2: 15,
    hi2: 30,
  },
  "Song Of Lethargy": {
    cd: 10,
    alt: 0,
    split: false,
  },
  "Soul Rip": {},
  "Spear Crusher": {
    cd: 8.5,
    alt: 0,
    split: false,
  },
  Spear: {
    cd: 0,
    alt: 3,
    split: false,
  },
  "Spin Kick": {
    cd: 10.5,
    alt: 0,
    split: false,
  },
  "Spirit Axe": {
    alt: 3,
  },
  Sprint: {},
  "Subzero Strike": {
    cd: 15.5,
    alt: 0,
    split: false,
  },
  "Swallow Reversal": {
    cd: 15,
    alt: 15,
    split: false,
  },
  "Sweet Soothing": {
    cd: 10,
    alt: 0,
    split: false,
  },
  Sword: {
    cd: 0,
    alt: 3,
    split: false,
  },
  "Symphony Of Horses": {
    cd: 10,
    alt: 0,
    split: false,
  },
  "Tanto Dagger": {
    alt: 3,
  },
  "Telekinetic Weapon": {
    cd: 10.5,
    alt: 15,
    split: true,
  },
  Telorum: {
    lo: 80,
    hi: 90,
    lo2: 75,
    hi2: 85,
    cd: 3,
  },
  Tenebris: {
    lo: 90,
    hi: 100,
    lo2: 40,
    hi2: 60,
  },
  "The Soul": {},
  "The Waaith": {
    cd: 1,
    alt: 0,
    split: false,
  },
  "Thunder Charge": {
    cd: 5,
    alt: 0,
    split: false,
  },
  "Thunder Spear Crash": {
    cd: 15,
    alt: 0,
    split: false,
  },
  "Tidal Trident": {
    cd: 14,
    alt: 0,
    split: false,
  },
  Trahere: {
    lo: 70,
    hi: 90,
    lo2: 0,
    hi2: 0,
  },
  Trickstus: {
    lo: 30,
    hi: 70,
    lo2: 15,
    hi2: 40,
  },
  "Triple Dagger Throw": {
    cd: 10.5,
    alt: 0,
    split: false,
  },
  "Triple Slash": {
    cd: 10,
    alt: 0,
    split: false,
  },
  "Triple Strike": {
    cd: 16,
    alt: 0,
    split: false,
  },
  Velo: {
    lo: 50,
    hi: 100,
    lo2: 50,
    hi2: 60,
  },
  "Vinifera's Song": {
    cd: 10,
    alt: 0,
    split: false,
  },
  Viribus: {
    lo: 15,
    hi: 30,
    lo2: 60,
    hi2: 75,
    cd: 3,
  },
  "White Fire Charge": {
    cd: 5,
    alt: 0,
    split: false,
  },
  "Wing Soar": {
    cd: 17,
    alt: 0,
    split: false,
  },
  Withstand: {
    cd: 6,
    alt: 0,
    split: false,
  },
  "Wrathful Leap": {
    cd: 11.6,
    alt: 0,
    split: false,
  },
  "Zealous Lunge": {
    cd: 15.5,
    alt: 0,
    split: false,
  },
};

// Only accept a unique, very close label. Keep unrecognized text editable.
export function recognize(raw: string) {
  const clean = (s: string) => s.toLowerCase().replace(/[^a-z0-9]/g, "");
  const a = clean(raw);
  if (!a) return raw;
  const distance = (b: string) => {
    let row = Array.from({ length: b.length + 1 }, (_, j) => j);
    for (let i = 1; i <= a.length; i++) {
      const next = [i];
      for (let j = 1; j <= b.length; j++)
        next.push(
          Math.min(
            row[j] + 1,
            next[j - 1] + 1,
            row[j - 1] + Number(a[i - 1] !== b[j - 1]),
          ),
        );
      row = next;
    }
    return row[b.length];
  };
  const ranked = Object.keys(moves)
    .map((name) => ({ name, cost: distance(clean(name)) }))
    .sort((x, y) => x.cost - y.cost);
  const best = ranked[0];
  // The last one or two characters of a wrapped card may form their own line.
  if (
    a.length >= 7 &&
    best.cost <= 2 &&
    ranked[1].cost > best.cost &&
    clean(best.name).startsWith(a)
  )
    return best.name;
  return best.cost <= Math.min(2, Math.floor(a.length / 5)) &&
    ranked[1].cost > best.cost
    ? best.name
    : raw;
}
