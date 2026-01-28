import type { Metadata } from "next";
import { Geist, Geist_Mono } from "next/font/google";
import "../globals.css";
import Header from "../components/Header";
import Footer from "../components/Footer";
import NeuralBackground from "../components/NeuralBackground";
import { Locale, translations } from "../data/translations";

const geistSans = Geist({
  variable: "--font-geist-sans",
  subsets: ["latin"],
});

const geistMono = Geist_Mono({
  variable: "--font-geist-mono",
  subsets: ["latin"],
});

export async function generateStaticParams() {
  return [{ locale: "en" }, { locale: "fr" }];
}

export async function generateMetadata({ params }: { params: Promise<{ locale: string }> }): Promise<Metadata> {

  const { locale: localeStr } = await params;

  const locale = localeStr as Locale;

  const t = translations[locale].metadata.home;



  return {

    metadataBase: new URL("https://app.soma26.com"),

    title: t.title,

    description: t.description,

    openGraph: {

      title: "Soma26",

      description: t.description,

      siteName: "Soma26",

      images: [

        {

          url: "/og-image.jpg",

          width: 1200,

          height: 630,

          alt: "Soma26 - Brain stimulation through music",

        },

      ],

      locale: locale === "fr" ? "fr_FR" : "en_US",

      type: "website",

    },

    twitter: {

      card: "summary_large_image",

      title: "Soma26",

      description: t.description,

      images: ["/og-image.jpg"],

    },

    icons: {

      apple: "/favicon/apple-touch-icon.png",

      icon: "/favicon/favicon.svg",

    },

  };

}



export default async function RootLayout({

  children,

  params,

}: {

  children: React.ReactNode;

  params: Promise<{ locale: string }>;

}) {

  const { locale: localeStr } = await params;

  const locale = localeStr as Locale;

  

  return (

    <html lang={locale} className="dark">

      <body

        className={`${geistSans.variable} ${geistMono.variable} antialiased bg-black text-white min-h-screen flex flex-col`}

      >

        <NeuralBackground />

        <Header locale={locale} />

        <div className="flex-grow">{children}</div>

        <Footer locale={locale} />

      </body>

    </html>

  );

}
