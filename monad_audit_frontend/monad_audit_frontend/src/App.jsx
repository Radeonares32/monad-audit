"use client"

import { useEffect, useMemo, useRef, useState } from "react"

/**
 * Monad Token Analyzer — Beautifully Centered Version
 * - Tüm içerik sayfada mükemmel şekilde ortalanmış
 * - Responsive tasarım ile tüm ekran boyutlarında harika görünüm
 */

const BASE_URL = "http://127.0.0.1:8080" // API adresiniz

// Yardımcı fonksiyon
function abbrev(addr = "") {
  if (!addr || addr.length <= 18) return addr || ""
  return `${addr.slice(0, 10)}...${addr.slice(-8)}`
}

const Risk = {
  Low: "low",
  Mid: "mid",
  High: "high",
}

export default function MonadTokenAnalyzer() {
  const [address, setAddress] = useState("")
  const [loading, setLoading] = useState(false)
  const [error, setError] = useState("")
  const [visible, setVisible] = useState(false)

  const [tokenName, setTokenName] = useState("")
  const [tokenSymbol, setTokenSymbol] = useState("")
  const [positiveFactors, setPositiveFactors] = useState([])
  const [negativeFactors, setNegativeFactors] = useState([])
  const [contractAnalysis, setContractAnalysis] = useState([])
  const [tokenMetrics, setTokenMetrics] = useState([])

  const [score, setScore] = useState(0)
  const [displayScore, setDisplayScore] = useState(0)
  const targetRef = useRef(0)

  const risk = useMemo(() => {
    if (displayScore >= 70) return Risk.Low
    if (displayScore >= 40) return Risk.Mid
    return Risk.High
  }, [displayScore])

  useEffect(() => {
    let raf = 0
    const duration = 900
    const start = performance.now()
    const initial = displayScore
    const delta = targetRef.current - initial

    const tick = (t) => {
      const e = Math.min(1, (t - start) / duration)
      const eased = 1 - Math.pow(1 - e, 3)
      setDisplayScore(initial + delta * eased)
      if (e < 1) {
        raf = requestAnimationFrame(tick)
      }
    }
    raf = requestAnimationFrame(tick)
    return () => cancelAnimationFrame(raf)
  }, [score, displayScore])

  async function analyzeToken() {
    setError("")
    if (!address || address.length < 42) {
      setError("Lütfen geçerli bir token adresi girin")
      return
    }

    setLoading(true)
    setVisible(false)

    await new Promise((res) => setTimeout(res, 500))

    try {
      const res = await fetch(`${BASE_URL}/scan`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          network: "monad_testnet",
          contract: address,
          weth: null,
          factory_v2: null,
        }),
      })

      if (!res.ok) {
        throw new Error(`API Hatası: ${res.status} ${await res.text()}`)
      }

      const responseData = await res.json()
      const result = responseData?.data?.Ok
      if (!result || result.length < 2) {
        throw new Error("API'den geçersiz veya eksik veri alındı.")
      }

      const details = result[0]
      const scores = result[1]

      const computedScore = scores.total ?? 0
      setScore(computedScore)
      targetRef.current = computedScore

      setTokenName("Analiz Edilen Token")
      setTokenSymbol(abbrev(details.address))

      const posFactors = []
      const negFactors = []
      details.items.forEach((item) => {
        if (item.level === "Warn" || item.level === "Error") {
          negFactors.push(`${item.message} (${item.area})`)
        } else if (item.level === "Info") {
          posFactors.push(`${item.message} (${item.area})`)
        }
      })
      setPositiveFactors(posFactors)
      setNegativeFactors(negFactors)

      setContractAnalysis([
        {
          k: "Proxy Kontrat",
          v: details.items.some((i) => i.area === "Proxy") ? "Evet ⚠️" : "Hayır ✓",
          ok: !details.items.some((i) => i.area === "Proxy"),
        },
        { k: "Honeypot Riski", v: details.honeypot_hint ? "Evet ❌" : "Düşük ✓", ok: !details.honeypot_hint },
        { k: "Sahiplik Vazgeçilmiş", v: details.renounced ? "Evet ✓" : "Hayır ⚠️", ok: !!details.renounced },
      ])

      setTokenMetrics([
        { k: "Toplam Skor", v: scores.total },
        { k: "On-chain Analiz Skoru", v: scores.onchain },
        { k: "Statik Analiz Skoru", v: scores.static_analysis },
        { k: "Davranışsal Analiz Skoru", v: scores.behavioral },
        { k: "Metadata Skoru", v: scores.metadata },
      ])

      setVisible(true)
    } catch (e) {
      console.error(e)
      setError(e?.message || "Bir şeyler ters gitti")
      setScore(0)
      targetRef.current = 0
      setVisible(true)
    } finally {
      setLoading(false)
    }
  }

  const riskBadgeClass = useMemo(() => {
    if (risk === Risk.Low) return "bg-green-500/10 text-green-500 border-green-500/30"
    if (risk === Risk.Mid) return "bg-yellow-500/10 text-yellow-500 border-yellow-500/30"
    return "bg-red-500/10 text-red-500 border-red-500/30"
  }, [risk])

  return (
    <div className="min-h-screen w-full flex items-center justify-center p-8 bg-gradient-to-br from-[#0f0a1e] via-[#1a0f2e] to-[#0f0a1e] relative overflow-hidden">
      <div className="absolute inset-0 overflow-hidden pointer-events-none">
        <div className="absolute top-20 left-20 w-96 h-96 bg-purple-600/20 rounded-full blur-3xl animate-pulse" />
        <div
          className="absolute bottom-20 right-20 w-96 h-96 bg-violet-600/20 rounded-full blur-3xl animate-pulse"
          style={{ animationDelay: "1s" }}
        />
      </div>

      <div className="relative z-10 w-full max-w-4xl">
        {/* Header Section */}
        <div className="flex items-center justify-between mb-8 flex-wrap gap-4">
          <div className="flex items-center gap-3">
            <div className="w-12 h-12 bg-gradient-to-br from-purple-600 to-violet-600 rounded-xl flex items-center justify-center shadow-lg shadow-purple-500/50">
              <svg className="w-7 h-7 text-white" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path
                  strokeLinecap="round"
                  strokeLinejoin="round"
                  strokeWidth="2"
                  d="M9 12l2 2 4-4m5.618-4.016A11.955 11.955 0 0112 2.944a11.955 11.955 0 01-8.618 3.04A12.02 12.02 0 003 9c0 5.591 3.824 10.29 9 11.622 5.176-1.332 9-6.03 9-11.622 0-1.042-.133-2.052-.382-3.016z"
                />
              </svg>
            </div>
            <h1 className="text-3xl font-bold bg-gradient-to-r from-purple-400 to-violet-300 bg-clip-text text-transparent">
              Monad Token Analyzer
            </h1>
          </div>
          <div className="flex items-center gap-2 px-4 py-2 bg-purple-900/20 rounded-lg border border-purple-500/30">
            <div className="w-2 h-2 bg-purple-500 rounded-full animate-pulse" />
            <span className="text-sm text-purple-300">Monad Network</span>
          </div>
        </div>

        {/* Main Content Card */}
        <div className="bg-gradient-to-br from-purple-600/10 to-violet-600/10 backdrop-blur-sm rounded-2xl p-8 border border-purple-500/20 shadow-2xl shadow-purple-900/50 mb-8">
          <div className="text-center mb-8">
            <h2 className="text-4xl font-bold text-white mb-3">Token Güvenlik Analizi</h2>
            <p className="text-purple-300 text-lg">Monad ağındaki token adresini girerek detaylı analiz yapın</p>
          </div>

          {/* Search Section */}
          <div className="bg-[#100a1f]/80 rounded-xl p-6 border border-purple-500/30 shadow-lg">
            <div className="flex gap-3 flex-col sm:flex-row">
              <input
                type="text"
                value={address}
                onChange={(e) => setAddress(e.target.value.trim())}
                onKeyDown={(e) => e.key === "Enter" && analyzeToken()}
                placeholder="Token adresini girin (örn: 0xFe14...0c50)"
                className="flex-1 bg-purple-900/30 border border-purple-500/30 rounded-lg px-4 py-3 text-white placeholder:text-purple-400/50 outline-none focus:border-purple-500 focus:ring-2 focus:ring-purple-500/20 transition-all"
              />
              <button
                onClick={analyzeToken}
                disabled={loading}
                className="px-6 py-3 bg-gradient-to-r from-purple-600 to-violet-600 rounded-lg font-semibold text-white flex items-center justify-center gap-2 hover:from-violet-600 hover:to-purple-600 transition-all disabled:opacity-70 disabled:cursor-not-allowed shadow-lg shadow-purple-500/50 whitespace-nowrap"
              >
                <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path
                    strokeLinecap="round"
                    strokeLinejoin="round"
                    strokeWidth="2"
                    d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z"
                  />
                </svg>
                {loading ? "Analiz Ediliyor..." : "Analiz Et"}
              </button>
            </div>
            {error && !loading && <p className="mt-3 text-sm text-red-400">{error}</p>}
          </div>
        </div>

        {/* Results Section */}
        {visible && !loading && !error && (
          <div className="space-y-6 animate-in fade-in slide-in-from-bottom-4 duration-500">
            {/* Token Info Card */}
            <div className="bg-gradient-to-br from-purple-600/10 to-violet-600/10 backdrop-blur-sm rounded-2xl p-6 border border-purple-500/20 shadow-xl">
              <div className="flex items-center justify-between flex-wrap gap-4">
                <div className="flex items-center gap-4">
                  <div className="w-16 h-16 bg-gradient-to-br from-purple-600 to-violet-600 rounded-full flex items-center justify-center text-2xl font-bold shadow-lg">
                    {tokenSymbol.charAt(0) || "T"}
                  </div>
                  <div>
                    <h3 className="text-2xl font-bold text-white">{tokenName}</h3>
                    <p className="text-purple-300">{tokenSymbol}</p>
                  </div>
                </div>
                <div className="text-right">
                  <p className="text-sm text-purple-400">Contract Address</p>
                  <p className="font-mono text-sm text-white">{abbrev(address)}</p>
                </div>
              </div>
            </div>

            {/* Score and Analysis Grid */}
            <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
              {/* Score Card */}
              <div className="bg-gradient-to-br from-purple-600/10 to-violet-600/10 backdrop-blur-sm rounded-2xl p-6 border border-purple-500/20 shadow-xl">
                <h4 className="text-lg font-semibold text-purple-300 mb-6 text-center">Güvenlik Skoru</h4>
                <div className="flex flex-col items-center">
                  <div
                    className="w-44 h-44 rounded-full flex items-center justify-center flex-col relative"
                    style={{
                      background: `radial-gradient(closest-side, #1a0f2e 89%, transparent 90% 100%), conic-gradient(#8b5cf6 ${displayScore}%, #2d2a41 0)`,
                    }}
                  >
                    <div className="text-5xl font-extrabold text-white">{Math.round(displayScore)}</div>
                    <div className="text-purple-400 text-sm">/ 100</div>
                  </div>
                  <div
                    className={`mt-6 inline-flex items-center gap-2 px-4 py-2 rounded-full text-sm font-semibold border ${riskBadgeClass}`}
                  >
                    {risk === Risk.Low && (
                      <svg className="w-4 h-4" fill="currentColor" viewBox="0 0 20 20">
                        <path
                          fillRule="evenodd"
                          d="M10 18a8 8 0 100-16 8 8 0 000 16zm3.707-9.293a1 1 0 00-1.414-1.414L9 10.586 7.707 9.293a1 1 0 00-1.414 1.414l2 2a1 1 0 001.414 0l4-4z"
                          clipRule="evenodd"
                        />
                      </svg>
                    )}
                    {risk === Risk.Mid && (
                      <svg className="w-4 h-4" fill="currentColor" viewBox="0 0 20 20">
                        <path
                          fillRule="evenodd"
                          d="M8.257 3.099c.765-1.36 2.722-1.36 3.486 0l5.58 9.92c.75 1.334-.213 2.98-1.742 2.98H4.42c-1.53 0-2.493-1.646-1.743-2.98l5.58-9.92zM11 13a1 1 0 11-2 0 1 1 0 012 0zm-1-8a1 1 0 00-1 1v3a1 1 0 002 0V6a1 1 0 00-1-1z"
                          clipRule="evenodd"
                        />
                      </svg>
                    )}
                    {risk === Risk.High && (
                      <svg className="w-4 h-4" fill="currentColor" viewBox="0 0 20 20">
                        <path
                          fillRule="evenodd"
                          d="M10 18a8 8 0 100-16 8 8 0 000 16zM7 9a1 1 0 000 2h6a1 1 0 100-2H7z"
                          clipRule="evenodd"
                        />
                      </svg>
                    )}
                    {risk === Risk.Low ? "Düşük Risk" : risk === Risk.Mid ? "Orta Risk" : "Yüksek Risk"}
                  </div>
                </div>
              </div>

              {/* Contract Analysis Card */}
              <div className="bg-gradient-to-br from-purple-600/10 to-violet-600/10 backdrop-blur-sm rounded-2xl p-6 border border-purple-500/20 shadow-xl">
                <h4 className="text-lg font-semibold text-purple-300 mb-4">Kontrat Özellikleri</h4>
                <div className="space-y-3">
                  {contractAnalysis.map((row) => (
                    <div
                      key={row.k}
                      className="flex justify-between items-center py-2 border-b border-purple-500/20 last:border-0"
                    >
                      <span className="text-sm text-purple-400">{row.k}</span>
                      <span className={`text-sm font-semibold ${row.ok ? "text-green-400" : "text-yellow-400"}`}>
                        {row.v}
                      </span>
                    </div>
                  ))}
                </div>
              </div>
            </div>

            {/* Factors Grid */}
            <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
              {/* Positive Factors */}
              <div className="bg-gradient-to-br from-purple-600/10 to-violet-600/10 backdrop-blur-sm rounded-2xl p-6 border border-purple-500/20 shadow-xl">
                <h4 className="text-lg font-semibold text-green-400 mb-4 flex items-center gap-2">
                  <svg className="w-5 h-5" fill="currentColor" viewBox="0 0 20 20">
                    <path d="M10 2a8 8 0 100 16 8 8 0 000-16zM8 14a.75.75 0 01-1.06-1.06L8.19 11.7l-1.25-1.25a.75.75 0 111.06-1.06l1.25 1.25 2.12-2.12a.75.75 0 011.06 1.06L10.31 12.9l1.25 1.25a.75.75 0 11-1.06 1.06L10 13.72l-2 2z"></path>
                  </svg>
                  Bilgilendirme
                </h4>
                <ul className="space-y-2">
                  {positiveFactors.length > 0 ? (
                    positiveFactors.map((txt) => (
                      <li key={txt} className="flex items-start gap-2 text-sm text-gray-300">
                        <svg
                          className="w-4 h-4 text-green-400 flex-shrink-0 mt-0.5"
                          fill="currentColor"
                          viewBox="0 0 20 20"
                        >
                          <path
                            fillRule="evenodd"
                            d="M18 10a8 8 0 11-16 0 8 8 0 0116 0zm-7-4a1 1 0 11-2 0 1 1 0 012 0zM9 9a1 1 0 000 2v3a1 1 0 001 1h1a1 1 0 100-2v-3a1 1 0 00-1-1H9z"
                            clipRule="evenodd"
                          />
                        </svg>
                        <span>{txt}</span>
                      </li>
                    ))
                  ) : (
                    <li className="text-sm text-gray-400">Bulgu yok.</li>
                  )}
                </ul>
              </div>

              {/* Negative Factors */}
              <div className="bg-gradient-to-br from-purple-600/10 to-violet-600/10 backdrop-blur-sm rounded-2xl p-6 border border-purple-500/20 shadow-xl">
                <h4 className="text-lg font-semibold text-red-400 mb-4 flex items-center gap-2">
                  <svg className="w-5 h-5" fill="currentColor" viewBox="0 0 20 20">
                    <path
                      fillRule="evenodd"
                      d="M8.257 3.099c.765-1.36 2.722-1.36 3.486 0l5.58 9.92c.75 1.334-.213 2.98-1.742 2.98H4.42c-1.53 0-2.493-1.646-1.743-2.98l5.58-9.92zM11 13a1 1 0 11-2 0 1 1 0 012 0zm-1-8a1 1 0 00-1 1v3a1 1 0 002 0V6a1 1 0 00-1-1z"
                      clipRule="evenodd"
                    />
                  </svg>
                  Uyarılar
                </h4>
                <ul className="space-y-2">
                  {negativeFactors.length > 0 ? (
                    negativeFactors.map((txt) => (
                      <li key={txt} className="flex items-start gap-2 text-sm text-gray-300">
                        <svg
                          className="w-4 h-4 text-yellow-400 flex-shrink-0 mt-0.5"
                          fill="currentColor"
                          viewBox="0 0 20 20"
                        >
                          <path
                            fillRule="evenodd"
                            d="M8.257 3.099c.765-1.36 2.722-1.36 3.486 0l5.58 9.92c.75 1.334-.213 2.98-1.742 2.98H4.42c-1.53 0-2.493-1.646-1.743-2.98l5.58-9.92zM11 13a1 1 0 11-2 0 1 1 0 012 0zm-1-8a1 1 0 00-1 1v3a1 1 0 002 0V6a1 1 0 00-1-1z"
                            clipRule="evenodd"
                          />
                        </svg>
                        <span>{txt}</span>
                      </li>
                    ))
                  ) : (
                    <li className="text-sm text-gray-400">Bulgu yok.</li>
                  )}
                </ul>
              </div>
            </div>

            {/* Score Distribution */}
            <div className="bg-gradient-to-br from-purple-600/10 to-violet-600/10 backdrop-blur-sm rounded-2xl p-6 border border-purple-500/20 shadow-xl">
              <h4 className="text-lg font-semibold text-purple-300 mb-4">Skor Dağılımı</h4>
              <div className="space-y-3">
                {tokenMetrics.map((row) => (
                  <div
                    key={row.k}
                    className="flex justify-between items-center py-2 border-b border-purple-500/20 last:border-0"
                  >
                    <span className="text-sm text-purple-400">{row.k}</span>
                    <span className="text-sm font-semibold text-white">{row.v} / 100</span>
                  </div>
                ))}
              </div>
            </div>

            {/* Warning Card */}
            <div className="bg-purple-900/20 backdrop-blur-sm rounded-2xl p-6 border border-purple-500/30 shadow-xl">
              <div className="flex items-start gap-3">
                <svg className="w-6 h-6 text-purple-400 flex-shrink-0 mt-0.5" fill="currentColor" viewBox="0 0 20 20">
                  <path
                    fillRule="evenodd"
                    d="M18 10a8 8 0 11-16 0 8 8 0 0116 0zm-7-4a1 1 0 11-2 0 1 1 0 012 0zM9 9a1 1 0 000 2v3a1 1 0 001 1h1a1 1 0 100-2v-3a1 1 0 00-1-1H9z"
                    clipRule="evenodd"
                  />
                </svg>
                <div>
                  <h5 className="font-semibold text-purple-300 mb-1">Önemli Uyarı</h5>
                  <p className="text-sm text-purple-400">
                    Bu analiz sadece bilgilendirme amaçlıdır ve yatırım tavsiyesi değildir. Kendi araştırmanızı yapın ve
                    yatırım yapmadan önce riskleri değerlendirin.
                  </p>
                </div>
              </div>
            </div>
          </div>
        )}
      </div>
    </div>
  )
}
