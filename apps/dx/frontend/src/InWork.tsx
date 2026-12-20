import { Empty, Head, type Go } from "./parts";
import { PAGES, type PageId } from "./pages";
import { T } from "./words";

/** A page that is drawn and not connected to the car yet: it says so and shows nothing made up. */
export function InWork({ page, go }: { page: PageId; go: Go }) {
  const name = PAGES.find((one) => one.id === page);
  return (
    <>
      <Head page={page} go={go} />
      <div className="panel">
        <div className="panelhead">
          <h3>{T(name?.title ?? "")}</h3>
        </div>
        <Empty>{T("Сторінка в роботі.")}</Empty>
      </div>
    </>
  );
}
