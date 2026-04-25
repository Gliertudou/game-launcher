export interface Game {
  id: number;
  name: string;
  exe_path: string;
  cover_path: string | null;
  category: string | null;
  play_count: number;
  last_played: string | null;
}

export interface InstalledGame {
  name: string;
  exe_path: string;
  icon_path: string;
}
