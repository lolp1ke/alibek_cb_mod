"use client";

import { Input } from "./ui/input";

export function HeaderSearch() {
  return (
    <>
      <Input
        id="search"
        name="search"
        type="text"
        placeholder="Search by the trade-pair"
        autoCapitalize="off"
        autoComplete="off"
      />
    </>
  );
}
