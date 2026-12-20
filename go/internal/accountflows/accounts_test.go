package accountflows

import "testing"

func TestALoginsOtherSpellingsShareItsKey(t *testing.T) {
	for plain, spellings := range map[string][]string{
		"ana@example.com": {
			" Ana@Example.com ", "ána@example.com",
			"a\u0301na@example.com", "a\u0301\u0301\u20ddna@example.com", "a\u064ena@example.com", "a\u0903na@example.com",
			"a\u200bna@example.com", "\ufeffa\u200d\u2060na@example.com", "a\u00ad\ufe0f\U000e0100na@example.com",
			"a\U000e0061na@example.com", "a\x01\u0080na@example.com", "ana@example.com \u200b",
			"ａｎａ＠ｅｘａｍｐｌｅ．ｃｏｍ", "ⓐ𝐧𝖆@example.com",
		},
		"李伟":    {"李\u200b伟", "李\u0301伟"},
		"ヒロ":    {"ﾋﾛ"},
		"김민준":   {"\u1100\u1175\u11b7\u1106\u1175\u11ab\u110c\u116e\u11ab"},
		"артем": {"Артём", "арте\u0308м"},
		"đạt":   {"ĐẠT", "\u0111a\u0323t", "dat"},
	} {
		for _, spelling := range spellings {
			if got, want := LoginKey(spelling), LoginKey(plain); got != want {
				t.Errorf("%+q counts as %+q, and %+q as %+q", spelling, got, plain, want)
			}
		}
	}
}

func TestAnIPv6AddressCountsInItsSlash64AndAnIPv4AddressAlone(t *testing.T) {
	for ip, network := range map[string]string{
		"203.0.113.7":          "203.0.113.7",
		"2001:db8:1:2:3:4:5:6": "2001:db8:1:2::/64",
		"2001:DB8:1:2::1":      "2001:db8:1:2::/64",
		"2001:db8:1:3::1":      "2001:db8:1:3::/64",
		"::1":                  "::/64",
		"::ffff:203.0.113.7":   "::/64",
		"fe80::1%eth0":         "fe80::/64",
		"unknown":              "unknown",
		"":                     "",
	} {
		if got := Network(ip); got != network {
			t.Errorf("%q counts in %q, not %q", ip, got, network)
		}
	}
}

func TestLoginsInAnyScriptHaveKeysOfTheirOwn(t *testing.T) {
	logins := map[string]string{LoginKey(""): ""}
	for _, login := range []string{
		"ana", "李伟", "王芳", "ひろ", "さくら", "김민준", "이서연", "राम", "गीता", "สมชาย", "มาลี", "محمد", "فاطمة", "דוד", "שרה", "አበበ", "გიორგი", "🍣",
	} {
		key := LoginKey(login)
		if other, ok := logins[key]; ok {
			t.Errorf("%q and %q both count as %q", login, other, key)
		}
		logins[key] = login
	}
}
