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
