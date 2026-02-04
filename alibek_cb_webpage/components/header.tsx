import Link from "next/link";
import { Button } from "./ui/button";
import { HeaderSearch } from "./header_search";

export function Header() {
  return (
    <header className={"flex justify-between items-center gap-4"}>
      <div>
        <Link href={{ pathname: "/" }} className={"flex gap-2 items-center"}>
          <img src="logos/cb-logo-trans-96.png" alt="logo" />
          <h1>Alibek's CB mod</h1>
        </Link>
      </div>

      <nav>
        <Button variant={"link"}>
          <Link
            href={{
              pathname: "/banks",
            }}
          >
            Banks
          </Link>
        </Button>
      </nav>

      <div>
        <HeaderSearch />
      </div>
    </header>
  );
}
