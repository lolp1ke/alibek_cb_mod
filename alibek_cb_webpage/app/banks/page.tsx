import { Header } from "@/components/header";
import { Button } from "@/components/ui/button";
import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@/components/ui/card";
import { ffetch } from "@/lib/ffetch";
import { Bank, bank_schema } from "@/schema_types/bank";
import Link from "next/link";
import { Suspense } from "react";
import z from "zod";

export default async function page() {
  const banks = await ffetch<{ banks: Bank[] }>(
    "/bank/banks",
    {
      method: "GET",
    },
    z.object({ banks: z.array(bank_schema) }),
  );
  if (!banks) {
    return <p>bruh.</p>;
  }

  return (
    <main className="flex flex-col gap-8 py-4">
      <Header />

      <Suspense fallback={<p>Loading</p>}>
        {banks.banks.map((bank) => {
          return (
            <Card key={bank.id}>
              <CardHeader className="flex flex-col gap-2">
                <CardTitle>
                  <Button variant={"link"}>
                    <Link href={{ pathname: `/bank/${bank.name}` }}>
                      {bank.name}
                    </Link>
                  </Button>
                </CardTitle>
                <CardDescription>
                  {bank.created_at.toLocaleDateString()}
                </CardDescription>
              </CardHeader>
              <CardContent></CardContent>
            </Card>
          );
        })}
      </Suspense>
    </main>
  );
}
