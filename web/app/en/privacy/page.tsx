import type { Metadata } from "next";
import Link from "next/link";

export const metadata: Metadata = {
  title: "Soma – Privacy Policy",
  description: "Privacy policy for the Soma application.",
};

export default function PrivacyPolicy() {
  return (
    <div className="min-h-screen p-8 sm:p-20 font-[family-name:var(--font-geist-sans)] bg-slate-950 text-slate-100">
      <div className="max-w-3xl mx-auto">
        <Link
          href="/"
          className="text-indigo-400 hover:text-indigo-300 transition-colors text-sm"
        >
          ← Back
        </Link>

        <h1 className="text-3xl font-bold mt-8 mb-6">Privacy Policy</h1>
        <p className="text-slate-400 text-sm mb-10">
          Last updated: January 28, 2026
        </p>

        <section className="space-y-8 text-slate-300 leading-relaxed">
          <div>
            <h2 className="text-xl font-semibold text-slate-100 mb-3">
              1. Introduction
            </h2>
            <p>
              Welcome to <strong>Soma</strong>, a brain stimulation through
              sound application developed by <strong>Guillaume Bailleul</strong>{" "}
              (hereinafter &quot;we&quot;, &quot;our&quot;, or &quot;the
              publisher&quot;). We place great importance on protecting your
              privacy. This privacy policy describes the data we collect, how we
              use it, and the rights you have.
            </p>
          </div>

          <div>
            <h2 className="text-xl font-semibold text-slate-100 mb-3">
              2. Data Collected
            </h2>
            <p>
              Soma is designed to respect your privacy. The application runs
              locally on your device and{" "}
              <strong>does not collect any identifiable personal data</strong>{" "}
              such as your name, email address, or phone number.
            </p>
            <p className="mt-3">
              However, we may collect <strong>anonymous usage data</strong> for
              the purpose of improving the service, including:
            </p>
            <ul className="list-disc list-inside mt-3 space-y-1 pl-4">
              <li>Audience analytics data (via Vercel Analytics)</li>
              <li>Aggregated browsing data (pages viewed, session duration)</li>
              <li>Device type and browser or operating system version</li>
            </ul>
            <p className="mt-3">
              This data is collected anonymously and cannot be used to
              personally identify you.
            </p>
          </div>

          <div>
            <h2 className="text-xl font-semibold text-slate-100 mb-3">
              3. Use of Data
            </h2>
            <p>The anonymous data collected is used to:</p>
            <ul className="list-disc list-inside mt-3 space-y-1 pl-4">
              <li>Improve the performance and stability of the application</li>
              <li>Understand how the application is used</li>
              <li>Fix potential issues</li>
            </ul>
          </div>

          <div>
            <h2 className="text-xl font-semibold text-slate-100 mb-3">
              4. Data Sharing
            </h2>
            <p>
              We <strong>do not sell or share</strong> your personal data with
              third parties for commercial purposes. Anonymous analytics data
              may be processed by our technical service providers (Vercel,
              Google Analytics) strictly for the purpose of improving the
              service.
            </p>
          </div>

          <div>
            <h2 className="text-xl font-semibold text-slate-100 mb-3">
              5. Cookies and Similar Technologies
            </h2>
            <p>
              The application may use cookies or similar technologies for
              audience analytics purposes. You can configure your browser to
              reject cookies. On the mobile application, no cookies are used.
            </p>
          </div>

          <div>
            <h2 className="text-xl font-semibold text-slate-100 mb-3">
              6. Data Storage and Security
            </h2>
            <p>
              All audio data is generated and processed locally on your device.
              No audio recordings are transmitted to our servers. Anonymous
              analytics data is stored on secure servers in accordance with
              applicable standards.
            </p>
          </div>

          <div>
            <h2 className="text-xl font-semibold text-slate-100 mb-3">
              7. Your Rights
            </h2>
            <p>
              In accordance with the General Data Protection Regulation (GDPR)
              and applicable data protection laws, you have the following
              rights:
            </p>
            <ul className="list-disc list-inside mt-3 space-y-1 pl-4">
              <li>Right to access your data</li>
              <li>Right to rectification</li>
              <li>Right to erasure</li>
              <li>Right to data portability</li>
              <li>Right to object to processing</li>
            </ul>
            <p className="mt-3">
              Since Soma does not collect any identifiable personal data, these
              rights primarily apply to anonymous analytics data. To exercise
              your rights, you can contact us at the address provided below.
            </p>
          </div>

          <div>
            <h2 className="text-xl font-semibold text-slate-100 mb-3">
              8. Protection of Minors
            </h2>
            <p>
              The application is not intended for children under 13 years of
              age. We do not knowingly collect data from children under 13.
            </p>
          </div>

          <div>
            <h2 className="text-xl font-semibold text-slate-100 mb-3">
              9. Changes to This Policy
            </h2>
            <p>
              We reserve the right to modify this privacy policy at any time.
              Any changes will be posted on this page with an updated revision
              date. We encourage you to review this page regularly.
            </p>
          </div>

          <div>
            <h2 className="text-xl font-semibold text-slate-100 mb-3">
              10. Contact
            </h2>
            <p>
              For any questions regarding this privacy policy, you can contact
              us:
            </p>
            <p className="mt-3">
              <strong>Guillaume Bailleul</strong>
              <br />
              Website:{" "}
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
            © {new Date().getFullYear()} Guillaume Bailleul. All rights
            reserved.
          </p>
        </footer>
      </div>
    </div>
  );
}
