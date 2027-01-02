import emblem from "../../../../look/brand/prowlone-dx-corner-2x.webp";
import { language, T } from "../words";

/** The program is for the screen of a computer, and so is its show: a narrower window has these words in its place. */
export const Narrow = () => (
  <div className="narrow">
    <img src={emblem} width={128} height={96} alt="" />
    <h1>{T("Показ — для екрана комп’ютера")}</h1>
    <p>{T("ProwlOne DX працює на комп’ютері або ноутбуці, і показ — це його справжнє вікно. Відкрийте цю сторінку на комп’ютері або розгорніть вікно браузера ширше.")}</p>
    <a className="primary" href={`/${language()}`}>
      {T("На сайт")}
    </a>
  </div>
);
