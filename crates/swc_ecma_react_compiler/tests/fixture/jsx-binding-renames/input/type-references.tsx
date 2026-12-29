import { useReactTable } from "@tanstack/react-table";
import { useEffect } from "react";

function Toolbar(_props: { table: unknown }) {
  return <button />;
}

function copy<T>(x: T): T {
  return x;
}

export function Page() {
  useEffect(() => {
    const table = "shadow";
    console.log(table);
  }, []);
  const table = useReactTable({});
  const copied = copy<typeof table>(table);
  const cast = copied as typeof table;
  return <Toolbar table={cast} />;
}
