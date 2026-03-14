import type { Metadata } from "next";
import Link from "next/link";

export const metadata: Metadata = {
  title: "Soma – Politique de confidentialité",
  description: "Politique de confidentialité de l'application Soma.",
};

export default function PrivacyPolicy() {
  return (
    <div className="min-h-screen p-8 sm:p-20 font-[family-name:var(--font-geist-sans)] bg-slate-950 text-slate-100">
      <div className="max-w-3xl mx-auto">
        <Link
          href="/"
          className="text-indigo-400 hover:text-indigo-300 transition-colors text-sm"
        >
          ← Retour
        </Link>

        <h1 className="text-3xl font-bold mt-8 mb-6">
          Politique de confidentialité
        </h1>
        <p className="text-slate-400 text-sm mb-10">
          Dernière mise à jour : 28 janvier 2026
        </p>

        <section className="space-y-8 text-slate-300 leading-relaxed">
          <div>
            <h2 className="text-xl font-semibold text-slate-100 mb-3">
              1. Introduction
            </h2>
            <p>
              Bienvenue sur <strong>Soma</strong>, une application de
              stimulation cérébrale par le son développée par{" "}
              <strong>Guillaume Bailleul</strong> (ci-après « nous », « notre »
              ou « l'éditeur »). Nous accordons une grande importance à la
              protection de votre vie privée. La présente politique de
              confidentialité décrit les données que nous collectons, la manière
              dont nous les utilisons et les droits dont vous disposez.
            </p>
          </div>

          <div>
            <h2 className="text-xl font-semibold text-slate-100 mb-3">
              2. Données collectées
            </h2>
            <p>
              Soma est conçue pour respecter votre vie privée. L'application
              fonctionne localement sur votre appareil et{" "}
              <strong>ne collecte aucune donnée personnelle</strong>{" "}
              identifiable telle que votre nom, adresse e-mail ou numéro de
              téléphone.
            </p>
            <p className="mt-3">
              Nous pouvons toutefois collecter des{" "}
              <strong>données d'utilisation anonymes</strong> à des fins
              d'amélioration du service, notamment :
            </p>
            <ul className="list-disc list-inside mt-3 space-y-1 pl-4">
              <li>Données d'analyse d'audience (via Vercel Analytics)</li>
              <li>
                Données agrégées de navigation (pages consultées, durée des
                sessions)
              </li>
              <li>
                Type d'appareil et version du navigateur ou du système
                d'exploitation
              </li>
            </ul>
            <p className="mt-3">
              Ces données sont collectées de manière anonyme et ne permettent
              pas de vous identifier personnellement.
            </p>
          </div>

          <div>
            <h2 className="text-xl font-semibold text-slate-100 mb-3">
              3. Utilisation des données
            </h2>
            <p>Les données anonymes collectées sont utilisées pour :</p>
            <ul className="list-disc list-inside mt-3 space-y-1 pl-4">
              <li>
                Améliorer les performances et la stabilité de l'application
              </li>
              <li>Comprendre comment l'application est utilisée</li>
              <li>Corriger les éventuels dysfonctionnements</li>
            </ul>
          </div>

          <div>
            <h2 className="text-xl font-semibold text-slate-100 mb-3">
              4. Partage des données
            </h2>
            <p>
              Nous <strong>ne vendons ni ne partageons</strong> vos données
              personnelles avec des tiers à des fins commerciales. Les données
              d'analyse anonymes peuvent être traitées par nos prestataires
              techniques (Vercel, Google Analytics) dans le cadre strict de
              l'amélioration du service.
            </p>
          </div>

          <div>
            <h2 className="text-xl font-semibold text-slate-100 mb-3">
              5. Cookies et technologies similaires
            </h2>
            <p>
              L'application peut utiliser des cookies ou des technologies
              similaires à des fins d'analyse d'audience. Vous pouvez configurer
              votre navigateur pour refuser les cookies. Sur l'application
              mobile, aucun cookie n'est utilisé.
            </p>
          </div>

          <div>
            <h2 className="text-xl font-semibold text-slate-100 mb-3">
              6. Stockage et sécurité des données
            </h2>
            <p>
              Toutes les données audio sont générées et traitées localement sur
              votre appareil. Aucun enregistrement audio n'est transmis à nos
              serveurs. Les données d'analyse anonymes sont stockées sur des
              serveurs sécurisés conformément aux normes en vigueur.
            </p>
          </div>

          <div>
            <h2 className="text-xl font-semibold text-slate-100 mb-3">
              7. Vos droits
            </h2>
            <p>
              Conformément au Règlement Général sur la Protection des Données
              (RGPD) et à la loi Informatique et Libertés, vous disposez des
              droits suivants :
            </p>
            <ul className="list-disc list-inside mt-3 space-y-1 pl-4">
              <li>Droit d'accès à vos données</li>
              <li>Droit de rectification</li>
              <li>Droit à l'effacement</li>
              <li>Droit à la portabilité</li>
              <li>Droit d'opposition au traitement</li>
            </ul>
            <p className="mt-3">
              Étant donné que Soma ne collecte aucune donnée personnelle
              identifiable, ces droits s'appliquent principalement aux données
              d'analyse anonymes. Pour exercer vos droits, vous pouvez nous
              contacter à l'adresse indiquée ci-dessous.
            </p>
          </div>

          <div>
            <h2 className="text-xl font-semibold text-slate-100 mb-3">
              8. Protection des mineurs
            </h2>
            <p>
              L'application n'est pas destinée aux enfants de moins de 13 ans.
              Nous ne collectons pas sciemment de données concernant des enfants
              de moins de 13 ans.
            </p>
          </div>

          <div>
            <h2 className="text-xl font-semibold text-slate-100 mb-3">
              9. Modifications de cette politique
            </h2>
            <p>
              Nous nous réservons le droit de modifier la présente politique de
              confidentialité à tout moment. Toute modification sera publiée sur
              cette page avec une date de mise à jour révisée. Nous vous
              encourageons à consulter régulièrement cette page.
            </p>
          </div>

          <div>
            <h2 className="text-xl font-semibold text-slate-100 mb-3">
              10. Contact
            </h2>
            <p>
              Pour toute question relative à cette politique de confidentialité,
              vous pouvez nous contacter :
            </p>
            <p className="mt-3">
              <strong>Guillaume Bailleul</strong>
              <br />
              Site web :{" "}
              <a
                href="https://www.bailleul.dev"
                target="_blank"
                rel="noopener noreferrer"
                className="text-indigo-400 hover:text-indigo-300 transition-colors"
              >
                www.base59.dev
              </a>
            </p>
          </div>
        </section>

        <footer className="mt-16 pt-8 border-t border-slate-800 text-slate-500 text-sm text-center">
          <p>
            © {new Date().getFullYear()} Guillaume Bailleul. Tous droits
            réservés.
          </p>
        </footer>
      </div>
    </div>
  );
}
