//! The default config and the texts as Rust text: a mod package ships only Rust and TOML.

pub const CONFIG: &str = r####"# StackOptimized for Horizon (Minecraft 26.4)
#
# Every item stacks to 64. Changes apply after a server/game restart.
#
# IMPORTANT: a player's game needs the same values as the server. Without a config of
# its own it has these built-in ones, so change them only together with the players'.

[settings]
# Print every changed item to the console at the start.
print_table = false
# false (default): the mod NEVER makes a stack smaller than it was
# (neither below vanilla nor below a size the mod has set before),
# because the game may cut stacks bigger than the new limit and items are lost.
# true: allow lowering (at your own risk, back up the world first).
allow_lowering = false
# The size of every item not named below (1..99), or "default" for the vanilla sizes.
all_items = 64
# Tools, weapons, armor and everything else with durability. true: they stack too, but the
# game refuses such items in places: the smithing table makes no netherite tools or armor
# and /give gives no tools.
durability_items = false

# Groups with a size of their own: shulker_boxes, beds, potions, minecarts, boats, banners,
# music_discs, buckets (the empty one), enchanted_books.
[groups]
# potions = 16

# Single items: item id = size (1..99). These override the groups.
# You can write "minecraft:snowball", "snowball" or the old Bukkit name SNOWBALL.
[items]
# "minecraft:ender_pearl" = 16
"####;

pub const I18N: &str = r####"en	uk	ru
# Commands
You don't have permission to use this command.	У тебе немає прав на цю команду.	У вас нет прав на эту команду.
Hold an item in your hand.	Візьми предмет у руку.	Возьмите предмет в руку.
Usage: /setmaxstacksize <1..99>	Як користуватися: /setmaxstacksize <1..99>	Использование: /setmaxstacksize <1..99>
{}: now {}, after a server restart {} ({})	{}: зараз {}, після перезапуску сервера {} ({})	{}: сейчас {}, после перезапуска сервера {} ({})
{}: now {}, after a server restart {}	{}: зараз {}, після перезапуску сервера {}	{}: сейчас {}, после перезапуска сервера {}
{}: saved, applies after a server restart	{}: збережено, діятиме після перезапуску сервера	{}: сохранено, вступит в силу после перезапуска сервера
{}: after a server restart {}	{}: після перезапуску сервера {}	{}: после перезапуска сервера {}
{} can't stack higher than {}: {}	{} не можна складати більше ніж по {}: {}	{} нельзя складывать больше чем по {}: {}
the size must be from 1 to {}	розмір має бути від 1 до {}	размер должен быть от 1 до {}
no more than {}	не більше {}	не больше {}
stays at least {} while allow_lowering = false (items in stacks bigger than the new size would be lost)	лишається щонайменше {}, поки allow_lowering = false (предмети в стаках, більших за новий розмір, пропали б)	остаётся не меньше {}, пока allow_lowering = false (предметы в стаках больше нового размера пропали бы)
this item can't stack higher: dupes or lost items	цей предмет не можна складати більше: дюпи або втрачені предмети	этот предмет нельзя складывать больше: дюпы или потерянные предметы
has durability: durability_items = false in the config	має міцність: у config стоїть durability_items = false	имеет прочность: в config стоит durability_items = false
a Create package with items inside: its machines take a stack for one package	посилка Create з предметами всередині: машини приймають стак за одну посилку	посылка Create с предметами внутри: машины принимают стак за одну посылку
Free an inventory slot: this item is used one at a time	Звільни одну клітинку інвентаря: цей предмет використовується по одному	Освободите одну ячейку инвентаря: этот предмет используется по одному
no config folder	немає теки config	нет папки config
could not read {}: {}	не вдалося прочитати {}: {}	не удалось прочитать {}: {}
config/{} has an error ({}); fix the file by hand, then try again	у config/{} помилка ({}); виправте файл вручну і спробуйте ще раз	в config/{} ошибка ({}); исправьте файл вручную и попробуйте снова
could not write {}: {}	не вдалося записати {}: {}	не удалось записать {}: {}
# The menu
StackOptimized (after restart)	StackOptimized (після перезапуску)	StackOptimized (после перезапуска)
Shulker boxes	Шалкери	Шалкеры
Beds	Ліжка	Кровати
Potions	Зілля	Зелья
Enchanted books	Зачаровані книги	Зачарованные книги
Minecarts	Вагонетки	Вагонетки
Boats	Човни	Лодки
Banners	Прапори	Флаги
Music discs	Платівки	Пластинки
Empty bucket	Порожнє відро	Пустое ведро
vanilla	ванільний	ванильный
Now: {}	Зараз: {}	Сейчас: {}
After restart: {}	Після перезапуску: {}	После перезапуска: {}
Warning: {}	Увага: {}	Внимание: {}
Left click: +1, right click: -1	ЛКМ: +1, ПКМ: -1	ЛКМ: +1, ПКМ: -1
Shift+left: +10, Shift+right: -10	Shift+ЛКМ: +10, Shift+ПКМ: -10	Shift+ЛКМ: +10, Shift+ПКМ: -10
Middle click or Q: remove (vanilla)	Середня кнопка або Q: прибрати (ванільний)	Средняя кнопка или Q: убрать (ванильный)
Click your own item below: add it	Клік по своєму предмету внизу: додати	Клик по своему предмету внизу: добавить
Changes apply after a server restart	Зміни діятимуть після перезапуску сервера	Изменения вступят в силу после перезапуска сервера
"####;
