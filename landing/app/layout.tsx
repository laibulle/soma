import type { Metadata } from "next";
import { Geist, Geist_Mono } from "next/font/google";
import "./globals.css";
import Header from "./components/Header";
import Footer from "./components/Footer";

const geistSans = Geist({
  variable: "--font-geist-sans",
  subsets: ["latin"],
});

const geistMono = Geist_Mono({
  variable: "--font-geist-mono",
  subsets: ["latin"],
});

export const metadata: Metadata = {
  metadataBase: new URL("https://app.soma26.com"),
  title: "Soma26 | Brain Stimulation through Music",
  description:
    "Unlock your full potential with science-backed audio frequencies. Soma26 helps you focus, relax, and sleep better.",
  openGraph: {
    title: "Soma26",
    description: "Brain stimulation through music.",
    siteName: "Soma26",
    images: [
      {
        url: "/og-image.jpg",
        width: 1200,
        height: 630,
        alt: "Soma26 - Brain stimulation through music",
      },
    ],
    locale: "en_US",
    type: "website",
  },
  twitter: {
    card: "summary_large_image",
    title: "Soma26",
    description: "Brain stimulation through music.",
    images: ["/og-image.jpg"],
  },
  icons: {
    apple: "/favicon/apple-touch-icon.png",
    icon: "/favicon/favicon.svg",
  },
};

export default function RootLayout({
  children,
}: Readonly<{
  children: React.ReactNode;
}>) {
  return (
    <html lang="en" className="dark">
      <body
        className={`${geistSans.variable} ${geistMono.variable} antialiased bg-black text-white min-h-screen flex flex-col`}
      >
        <Header />
        <div className="flex-grow">{children}</div>
        <Footer />
      </body>
    </html>
  );
}
