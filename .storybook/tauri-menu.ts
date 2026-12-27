// Stands in for @tauri-apps/api/menu, which works only inside an app.
import type { MenuItemOptions } from '@tauri-apps/api/menu';
import { action } from 'storybook/actions';

export class Menu {
  private constructor(private items: MenuItemOptions[]) {}
  static async new({ items }: { items: MenuItemOptions[] }) {
    return new Menu(items);
  }
  async popup() {
    action('menu')(this.items.map((i) => i.text));
  }
}
