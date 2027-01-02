# The look of ProwlOne DX

The rules a page of ProwlOne DX keeps, in one place. They were agreed with the owner between
2026-12-07 and 2026-12-28, most of them at the screen, and stood in five: the description of the
prototype the window was drawn from, `ADR-0047`, two stylesheets and a test. On 2026-12-27 he asked
that the whole application be held against them, and what had come apart is told in the journal of
that day.

Read this before a page is added or restyled, and change it in the same commit as a rule. What the
three applications share - the colours, the keys, the instruments - is `apps/look` (`ADR-0047`); the
page's own layout is `apps/dx/frontend/src/dx.css`. **T** marks what a test holds (`Look.test.ts` of
either window, `scroll.test.ts`, `App.test.tsx`, `Hints.test.tsx`, `Procedures.test.tsx`); the rest is measured in the
built window.

## No page opens empty (2026-12-27)

- **A page that has nothing to show yet is closed.** The menu has a lock beside its name, and a press
  on it leads nowhere: a window says what is to be done first, step by step - the data, the cable, the
  ignition, the engine, the check - with what is done ticked, the one step to do now in gold with its
  own key, and the rest under it. When the last is done the page that was pressed opens by itself.
  **T** The same is so of every key inside a page that leads to a closed one, and of a page that stood
  open when its car was taken off the cable without having been read.
- **Nobody goes on without the engine.** Where the car's number does not say which of the year's
  engines it is - and its kind alone is not enough - it is chosen before the first block is asked: the
  check does not begin and no page opens until then. **T** There is no «not determined» among the
  engines, and a car already met on this computer is not asked about again.
- A nought is a count of something asked. Before the car's blocks are known a tile has the quiet dash
  and the network is not drawn; before one of a line was asked, the line has only their number. **T**
- **A press is answered at once.** What was pressed shows that it was taken, and the step after it says
  what is being waited for, however long the core is busy: an engine chosen is ticked and the check is
  under way in the same moment, and an ignition switched on is not asked for. **T** (An answer that came
  after five seconds looked like a press that had not worked, 2026-12-27.)
- What needs what is one table, `steps.ts`: the overview nothing, the digital model the data alone, the
  faults and the network the car, every other page the whole check. A new page has a row there. **T**
- **A person with no cable at hand is led to the digital model** by the same steps, and they come back
  over the overview once its ignition is on. A model has the engine it was chosen with: it is not asked
  about, and its steps speak of no cable. **T**
- A page may have nothing for this car whatever is done: SDD has no such check for it. It stays closed,
  the window over it says so in place of the steps, and no key leads to it. Data that are older than
  the page are told apart from that: of the car they say nothing. **T**
- What did not answer is said on the page it is missing from, and not left to be missed.

## Type and colour

- One family, `'Segoe UI', Arial, sans-serif`; figures that change stand in columns (`tabular-nums`).
- Five sizes, 12, 14, 16, 20 and 28 px, and two weights, 400 and 600. **T** Words drawn inside a
  picture are never under 12 px on the screen, however small the picture stands: a dial's low
  figures and its unit are drawn larger as the dial is smaller.
- Letters are set apart by 1.5 px in small capitals, −0.5 px in the 28 px titles, 1.4 px in the name.
- A word is at least 4.5 to 1 on its ground, by night and by day. **T**
- A colour is asked for by the look's name and never written on a page. **T**
- A state is said by a word or a mark beside its colour, never by the colour alone. What nobody has a
  limit for has its figure and no mark: of the older gearbox's five clutches one is judged.

## The grid

- The page is four quarters with 12 px between them, and 12 px between everything that stands one
  under another. **T** The car's own plates on the overview are three equal ones.
- Corners come from the look by name: 5 px a key, 4 px a plate, 7 px a panel and a window. **T**
- Three lists of equal weight share the three quarters equally, and what to do about them has the
  fourth.
- A list has three quarters and what is chosen in it one. Where what is chosen is itself long - a
  procedure's steps, what to check - each has a half. On «Цифрова модель» the car chosen has at least
  300 px: under 1920 points its lists of years and engines find no room in a quarter.
- A panel has 18 px above and 20 at its sides, 14 and 20 in a laptop's window.
- Two panels side by side have their titles on one line, whatever key or plate stands in either.
- A group's name in a list is gold small capitals, on every page alike. **T**
- Rows that belong to no group stand first: under a group's last row such a one is read as its own. **T**
- A value in our own words begins with a capital letter, as SDD's beside it do; a unit keeps its small one. **T**

## Tiles

- The catalogue of «Цифрова модель» is tiles of its own: a car's picture over its name, five in a row,
  four under 1280 points and three under 1200. A search leaves some of them out and changes the size of
  none. The one chosen has a gold rim and a tick.
- At most four in a row, all of one height: the caption, the words under it, the figure at the
  right, 28 px. A word or a date in the figure's place is 20 px, a figure that is not known a quiet
  dash. Where a caption finds no room beside its figure the whole row steps down together
  (`fitTiles`).
- Where the tiles are the steps of something the person is doing, the one under way has a gold rim on a
  lighter ground, and its words say what to do. The words of such a row change while it is looked at,
  so the page keeps the room for them (`steady`) and the row never steps down a size; under 1700
  points a step's name has the whole of its line, and two lines are kept for its words. **T** The four
  values of «Пропуски запалювання», of «Паливна суміш», of «Ланцюг ГРМ», of «Коробка передач» and of «AdBlue» keep one
  line for theirs, and under 1366 points the figure has a line of its own. The longest word has its room beside
  the figure in every language: the space round them gives way, and the two do not touch.
- The views of one page have rows of tiles that are one to the eye (`paired`, «Пам'ять авто»): of one
  height, two lines kept for their words, three under 1280 points, the figure in one place, and both a size
  smaller under 1800 points, whichever has the longer words. «Історія сесій» has them too, and one of its
  tiles is a day and a car's name: under 1920 points neither goes beside the other, so the day stands under
  its caption, at the left as words do, and the name has the whole line under it. Their height is what the
  longest words of any view need, in the language that needs the most.
- A tile whose figure is asked for says before its words whether it is as it should be, a tick or a cross,
  and not by its colour alone; its words then say how much is asked for. One cross at a time, on what the
  person is told to do first. **T**
- Live data: the parameter's name has the whole line, under it the lowest and the highest, and at
  the right on their line the value with its unit. **T** Between the dials of a laptop the value has
  a line of its own, and three or four tiles leave the lowest and the highest to the table under
  them, which has a column for each. The panel is as high as its dials, whatever is ticked.
- What goes with a code has a view of its own there (`ADR-0061`): a row of four figures across the page in the
  place of the dials, so that a laptop shows seven rows of the table and not two. A name has two lines of its
  tile, and a third where it needs it; the words several names in three parts begin with alike stay in the table
  alone. States, three of one thing and more, stand under its name as under a group's, and the number in it goes
  where nothing is lost by that. **T**
- What a block knows beyond its list (`ADR-0064`) is the second half of the same quarter: a switch of two halves under the
  search, and under the list one foot of one height in both, so that neither moves the list. Beside the name stands what the
  block has said, where the unit stands in the list. A state told in several words goes under the name, and between 1051
  and 1500 points so does everything: a name needs the line. In a low window what is said above the answers keeps to
  what is to be done. **T**
- The table of the live values under 1280 points has no column for the block: its short name stands after the
  parameter's. Up to 1500 the cells draw closer, for a name needs the room more than what is between them.

## Keys and plates

- What is pressed is 44 px high on a page, the key on the model's plate with it. A page's name in the
  side column is 34, and in a window under 970 px high less, down to 28, and under 793 px to 24; what
  stands round the names draws closer below 1018, 880 and 793 px, each where one of them would no longer
  go in whole with a car's plate over them, which is higher than the empty one, and below 736 px the
  first group's own name gives way. So every name is in sight from 696 px, what a laptop of 768 lines
  leaves to a window. Fifteen go in there, and there are fourteen since 2027-01-02, when «Двигун» took the
  place of two: a check that is made of the same thing as another is a view of its page, and not a name more.
  It is measured with a car connected. The switch of day and night is drawn 36 and
  pressed on 44. Agreed exceptions, in windows up to 1100 px high: the overview's links, 28 and 40; the
  engines on the car's own plate share the height it has; on «Цифрова модель» the fields 40, what is
  wrong with the car 36 a row and the keys beside a number 28, and up to 800 px high 34 and 30, so that
  its gold key is never below the window's edge.
  Among the steps to a closed page an engine's row is 36 in a window up to 1000 px high, so that ten
  of them go into a laptop's window with little to scroll.
- The digital model is one line of the side column, a page's name like the others, over «Перейти на
  Pro» and always in sight (2026-12-28; its box there had left room for eight names of twelve on a
  laptop). Its plate stands over every page but its own, and has two keys of words: the one that leads there, and
  «Що це?», a small window with what such a model stands on, what it is for and what of it is made up
  (2027-01-02). **T**
- Gold is for the one step a page is for, dark metal for the rest; what is switched lies flat.
- A plate is 28 px high, 12 px semibold, and plates of one kind keep one width, 108 px, as «Деталі»
  beside them does.
- What a key does is said by the words on it, and what is to be known before it is pressed stands on the page: a hint over a
  key comes late, covers what is under it and is found only by who has stopped there. A key with a sign on it alone - a
  cross, an arrow, the sun - has what it does as its hint (`Sign` in `parts.tsx`), and so has a block's letters where its
  name does not stand beside them (2027-01-01). **T**
- «×» stands at the right of the title of what is chosen, «Стерти коди» under the table's right
  edge, always in sight.

## The emblem

- One leopard in the whole window, the owner's drawing of 2026-12-26 with the rain of fault codes.
  Where no car is known yet the first page has it whole, in its own gold rim; the corner of the side
  column, on every page, has the head and the rain behind it, cut out of the same drawing, 64 by 48.
  The words of the drawing are left out there: the name stands beside it. **T**
- The application's icon is the square drawing from 64 px up, and his eye in the engine's outline
  under that.

## Nothing jumps, and there is a way back (2026-12-27)

- **A key inside a page that leads elsewhere gets an evident way back**: «← Повернутися до …» at the
  head of what it led to, and the page comes back as it was left. **T** That is so of a jump inside
  one page too: from a reset to its whole procedure, from the sessions to two of them side by side.
  What one was led there for says so at the right for as long as it is looked at, and has its own cross: a code
  among the live data, with what may be behind it. The way back leads to the code, open. **T**
- **What goes with an opened code stands in one box beside its words**, a key and a line or two to each: first the
  check made for it, then its live values. **T** Under 1152 points there is no room for the code's two times beside
  it, and the box goes over the words, its parts side by side.
- **A switch moves neither a key nor a column.** The lists it changes between have the same columns,
  each with a width of its own. **T** On a laptop the self tests keep three quarters and the whole
  procedures take a half; there the switch stands at the left, where it stays. In «Історія сесій» this car's
  sessions and every car's are one table: over each car stands its name, its years, its number and how many it
  has, in the row the groups of every list have, and the search stands before the switch and not in its place.
- To choose a row moves no title. Another car moves nothing either: the car's card in the side column is
  as high for a name of one line as for a name of two.
- What is looked at while the car is driven, «Стоп-старт», changes marks, figures and words and nothing
  else: no row, tile or panel moves or grows from its first step to its last, and nobody has to press
  anything on the way. «Пропуски запалювання», looked at with the engine running, keeps the same rule:
  the engine is drawn for the room it has and stands still while its counts grow. An engine nothing
  says the places of has a row for each cylinder, by its number, in the gearbox's rows: they share the
  height of the panel, which is as large before the engine has said which it counts. So does «Коробка
  передач» through the whole of its drive: what to do at this moment stands in a box of its own in the
  quarter beside the clutches, 78 px high whatever it says, with its mark before it. **T** It stands
  where it stood while the names over it grow fewer: two lines are kept for them. The page's other view,
  the gears, is the same frame: the keys between the two stand in the head of its panel and move nothing,
  the ring fills by a mark a second, and the rows change their marks and words alone. Both keys under a
  gear that does not engage are in sight on a laptop: the report's says one word there, and its whole
  name to one who hears it. And «Паливна
  суміш»: its columns, or its table, stand whole before the first number has come, and what is not
  measured yet has a mark in its place. **T** The key that ends a check and begins it anew keeps its
  width under either word. On the drive of «AdBlue» the point on its map moves, and the figures over
  it; the map, its zone and the tank beside it stand. **T** The point is hollow while the car stands,
  gold while it is where it is wanted or on its way there, and has a cross's colour together with the
  cross on the tile that says what is off.
- «Пам'ять авто» is four views of one page (2026-12-30 to 2027-01-02), the switch in the head of the panel, its keys
  of one width, a little narrower in a window under 1400 px so that the head keeps one row. Where a car does not remember one of them its key has a lock, and a press says why. **T** The
  places of a crash are there from the first moment of the reading and are the same for a car that had none:
  the five seconds before the hit, the car from above, what fired, two facts. They are filled when the reading
  is over, both hits at once, and to choose between the two moves nothing.
- «Двигун» is what is made of the engine itself (2027-01-02): the misfires, the mixture and the timing chain, three views of
  one page, their keys in the head of the panel, of one width, in one place under each. No engine has all three: the page opens
  with the first this one has, a key that is not for it has the lock and says why, and where none is for it the page itself
  is closed. **T** What explains a view is a line of its own under the head, and never stands between its name and the keys.
  The two a petrol engine has are as high as each other in every window.
- «Ланцюг ГРМ» stands whole while the engine warms up: the two wheels with the chain between them, both angles' limits and
  the sessions before, each where it will be with its number. The figure on the wheel is said again beside it. A chain past
  its limit hangs slack, its mark is heavier, its figure has the cross and its point on the chart is a square: none of it is
  told by the red alone. **T** Where a laptop has no height for the chart, its figures stand in a line over their days.
- The car from above is drawn as it lies, its front to the right. What fired is gold, thick, and has its number,
  which the list under it repeats; what did not is a thin broken outline; the hit is an arrow and a thick edge
  on its side. So nothing in it is told by colour alone. **T**
- Where the alarm was set off is on the same car (2027-01-01), each place by a shape of its own: a door stands open, a
  bonnet or a boot has a thick edge, movement inside is waves from the sensor, a car that rocked has gold wheels. How
  many times hangs on a thread from it, in two rows, over the car and under it, never one number on another; its words
  stand beside the number only where there is room for them, for the list beside has them all. **T** The times are one
  under another, the day said at the first of it; what set it off the most is in full ink and is the head of what is
  said beside. What is the driver's is not drawn where nobody knows on which side the driver sits, and that is said. **T**
- «Бездоріжжя» is the whole way as one bar and what of it lay off the road drawn larger under it (2027-01-02), a beam from
  the one to the other. Every ground is told by its drawing and its name, never by a colour alone; the columns stand on the
  drawings, and each number on its column. Where a mode is under a pixel of the bar it keeps its name and its number. The
  panel's mileage is a mark on the bar where the counters do not agree with it. Where there is nothing to draw the module's
  numbers are named in the same place. A mode a car has not got has no column. **T**
- What says how a person drove goes into a file for others by a tick alone, and the tick is off each time. **T**
- The report's window (2026-12-31) has a head and keys that stand, and the paper between them scrolls, the place of
  its bar kept. Its two papers, the check's and the one before buying, have one window: to change between them moves
  nothing but the paper. No half of a paper is shown: what it still waits for is said in its place, under the car it
  is of, with what to do and a key where there is something to press. **T** An earlier session has the first of them
  alone, and no switch.
- **Why something asked for was not done stands where its result would have stood**: a file that is no session's (2027-01-01)
  says so in the place of the session's details. **T** It comes into sight by itself where the window is small. What came from
  outside is marked in its row in words, «з файлу», **T** and is brought into sight as a chosen row is.
- The details beside a list keep the room for their bar as the list does: nothing in them shifts when
  another row, or another step, makes them longer than the page.
- The engine of macOS 12 (Safari 15) draws this window too. What it does not know - container queries,
  their units - has a way beside it: `@supports not (container-type:inline-size)` and the window's width.
  A measure the page sets is given by a plain rule first, never registered: where it was, the side column
  lost its margin there in every version up to 2.2.3. **T**
- A name has room for its longest word in every language. Where a laptop's half of the page leaves
  none, a small figure goes under the name instead of into a column: the number of a procedure's
  steps does so under 1600 points. **T**

## The scroll

- From 1280 by 768 up the page stands, and only what has no room scrolls: a table's rows, a drawing,
  the details. A smaller window scrolls as a whole, under the bar.
- Under 1280 points what to do on «Стоп-старт», and what was found on the checks after it, stand
  first, over the whole width and always of one height, so that what is under them stays where it is.
- What says what one reads stays in sight: the section's title, the columns' names, the group's
  name, the line's, the module's beside its codes, the dials. **T** in part. A table inside a row
  is not such a list: its head goes with it, or it would lie over the names of the columns. **T**
- What was chosen stands beside the title while it is one thing or two; more of it goes with the
  list, for the title's place is taken from what is read. **T**
- The wheel moves what is under the pointer. A list rests on a whole row and ends on one, and its
  lower edge fades over 24 px while more lies below.
- One bar, 6 px, everywhere; none inside another. A window opens at its title; the report's opens each paper at its head.
- What a page is for stays in sight where a list beside it grows: on «Цифрова модель» what may be wrong with
  the car scrolls between its fields and its keys, what the chosen car can show first, and the plate itself
  does not. **T**
- While the car is driven the names of what is looked at stand, and only their marks and states change: a name
  that says its state as well («... ще холодні», «... працюють») breaks in a laptop's window and moves the rows
  under it. **T**

## On paper (2026-12-31)

- The day, whatever the screen wears, on white. The marks and the line of what the cluster shows are printed with
  their grounds, for they say something by them; the page's own ground is not.
- The margins are the sheet's own, and it has them on every page a long table runs on to, so the browser is left no
  room for an address and a date of its own. The names of the columns begin every such page. A4 and Letter alike.
- A row is not torn between two pages, a title does not end one, and a foot does not begin one alone.
- The paper before buying is two sheets where the car's codes let it be: the first for the talk, with the place for a
  name, the second with what it rests on. What only paper needs is not drawn on the screen.
- A paper kept as a file is called what it is: the report, the car, the day. **T**

## In a browser (2027-01-02)

- The show on prowlone.com is this window and no other (`ADR-0066`), so every rule here is its rule too. What it has beside
  the application's: two keys in one row at the foot of the side column, gold to the download and dark to the site, in the
  place of the edition's one; the cars of the catalogue it does not have, dimmed and not to be pressed; and by a list that is
  a part of the application's one quiet line of 12 px that says how many there are. **T**
- A window under 1000 points has words in its place, with the key back to the site.

## The windows it is seen in

1920 × 1010 first, then 1440 × 900, 1366 × 768, 1366 × 700, 1280 × 768 and 1050 × 700; by night and
by day; in Ukrainian, English and Russian. The cable is a computer's, so no phone is among them.
