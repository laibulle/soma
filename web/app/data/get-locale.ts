import { headers } from "next/headers";
import { Locale } from "./translations";

export async function getLocale(): Promise<Locale> {
  const headersList = await headers();
  const acceptLanguage = headersList.get("accept-language");

  if (acceptLanguage && acceptLanguage.includes("fr")) {
    return "fr";
  }

  return "en";
}
