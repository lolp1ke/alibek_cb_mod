import type { Metadata } from "next";
import "./globals.css";

export const metadata: Metadata = {
  title: "Alibek's Central Bank mod",
  description: "Webpage for tracking exchange rates",
};

export default function RootLayout({
  children,
}: Readonly<{
  children: React.ReactNode;
}>) {
  return (
    <html lang="en" className={`dark`}>
      <head>
        <meta name="apple-mobile-web-app-title" content="Alibek's CB mod" />
      </head>

      <body className={`antialiased`}>{children}</body>
    </html>
  );
}
