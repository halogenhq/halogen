package emailtexts

import "halogenhq.dev/halogen"

// TextsOf returns the store of an email's texts.
func TextsOf[U User](p *Plugin[U], email Declared) halogen.TableSource[LanguageText, U] {
	return texts[U]{p, email.declared()}
}
