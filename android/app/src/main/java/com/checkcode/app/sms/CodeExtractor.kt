package com.checkcode.app.sms

object CodeExtractor {

    private val PATTERNS = listOf(
        // Chinese: 验证码: 123456, 验证码为123456, 验证码是 123456
        Regex("""验证码[：:\s为是]*?(\d{4,8})"""),
        // English: Your code is 123456, verification code: 123456
        Regex("""(?:verification|verify|confirm(?:ation)?|security|auth(?:entication)?)\s*code[：:\sis]*?(\d{4,8})""", RegexOption.IGNORE_CASE),
        // Generic: code: 123456, code is 123456
        Regex("""\bcode[：:\s]+(\d{4,8})""", RegexOption.IGNORE_CASE),
        // OTP patterns
        Regex("""\bOTP[：:\s]+(\d{4,8})""", RegexOption.IGNORE_CASE),
        // PIN patterns
        Regex("""\bPIN[：:\s]+(\d{4,8})""", RegexOption.IGNORE_CASE),
        // Fallback: standalone 4-8 digit number (lower confidence)
        Regex("""\b(\d{6})\b"""),
    )

    data class ExtractResult(val code: String, val confidence: Float, val pattern: String)

    fun extract(smsBody: String): ExtractResult? {
        for ((index, pattern) in PATTERNS.withIndex()) {
            val match = pattern.find(smsBody) ?: continue
            val code = match.groupValues[1]
            // Earlier patterns have higher confidence
            val confidence = 1.0f - (index * 0.15f)
            return ExtractResult(code, confidence, pattern.pattern)
        }
        return null
    }
}
