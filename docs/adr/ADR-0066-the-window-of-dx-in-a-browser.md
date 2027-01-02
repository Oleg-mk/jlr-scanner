# ADR-0066: The window of ProwlOne DX in a browser

- Status: **Accepted, 2027-01-02**, on the owner's «так робимо» to the proposal put to him that morning: the
  real window on prowlone.com, pressed through with a digital model, with nothing to install.
- Refines: `ADR-0049`, whose digital model it shows, and `ADR-0045`, whose contract types its recording keeps.
  `ADR-0036` is not touched: there is no cable and no car behind it, and it sends nothing anywhere.
- Scope: what the show is made of, what goes out with it and what does not, and where it differs from the
  application.

## Context

Who comes to the site sees pictures. To press anything a person had to ask for a code, download the application
and install it. The owner asked first whether one code for everybody could open the application once on a
computer. The data of a model would go out with it, to anybody, and that was agreed to wait for a lawyer's word.

The window of ProwlOne DX is a page over one object: `core.ts` alone speaks with the shell, and everything the window
knows comes as an answer to one of its calls.

## Decision

1. **The show is the application's own window**, the same source, built by `vite.show.config.ts` over another core
   (`show/recorded.ts`). It is not drawn anew and has no pages of its own: a page that changes in the application
   changes in the show with the next version of it.
2. **That core plays what was written down.** Every answer in it was given by the digital model to the released
   application, once: for one car, in good order and with nine things wrong with it. What runs in time is played
   in its time. What was not written down is refused as the application refuses it, and never made up.
3. **What goes out is one made-up car as its screens show it**: about 150 kB packed. The data of ProwlOne DX
   are not in it, nor how a module is asked and the bytes it answers with. The complaints are those the recorded
   car has reason for, and the steps of the service procedures are not there: the page says that they are in the
   application. Beside a list that is a part stands how many the application has.
4. **Where the show differs is said by one object**, `show/show.ts`: the one car and engine that can be pressed, the
   troubles written down, the two keys at the foot of the side column - to the download and to the site - in the
   place of those of the edition, and no key that opens a file of this computer. In the application that object is
   nothing, and none of it is seen there.
5. **It says what it is over every page**: «Показ у браузері: цифрова модель». «Що це?» beside it, in the
   application too, answers what the owner said a person would ask: what such a model stands on, what it is for,
   what of it is made up; and it adds what it does not prove.
6. **Not on a phone.** A window under 1000 points has words in its place, and the site's key to it is not shown there.
   The application has no such size, and the show has none that the application has not.
7. **It is the released version.** With every version the answers are written down anew by the version that goes out,
   and the show is built from the same commit. The tools that write and pack them stand outside the repository with the
   other tools of a release, for they need the data.
8. **The car is a Discovery 4 of 2015 with the 3.0 V6.** Most of the window's pages open for it, and SDD has the record of a
   crash on that car from 2015 on: two of the nine troubles live in that record. The list has this generation as «2014 і
   новіші», and the application makes a model of its first year; the show's was asked as a car of 2015, its number
   says so, and by the number the window names the year, as it does of a real car.

## Amendment, 2027-01-02: ahead of the release, on the owner's word

Recorded and put out a second time the same day, on his «Так, онови»: the digital model had become one car of one country
(`ADR-0049`, the second amendment of that day), and the show open to everybody still had a Discovery with two driven wheels.
It was recorded by a build of the working tree, and its window is that tree's; the version at the foot of the side column is
2.2.9 still. With 2.2.10 the two are one again, by the seventh rule.

## Consequences

- Nothing of a visitor is asked or kept: the files are fixed, the show calls no server but the site's own count of visits, as
  every page there does, and the language and the day's look are remembered in the visitor's own browser.
- A change of a contract type breaks an older recording. The tests hold the core that plays (`Recorded.test.ts`) and what
  the window leaves out (`Show.test.tsx`); whether the recording itself is right is seen by the same walk made in
  the application and in the show, whose words are set against each other line by line.
- It proves nothing of a car, as the digital model does not (`ADR-0020`).
