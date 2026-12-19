package halogen

import (
	"testing"

	"halogenhq.dev/halogen/i18n"
)

func TestANotificationReadsInTheLocaleOfTheRequestThatSendsIt(t *testing.T) {
	words := i18n.NewCatalog("shop", "left", "restock").
		Messages("en", []byte(`{"left": "5 left in stock", "restock": "Restock"}`)).
		Messages("vi", []byte(`{"left": "Còn 5 trong kho", "restock": "Nhập thêm"}`))
	low := NewNotification("Pulse Sport Earbuds").
		Body(words.Label("left")).
		Actions(NewNotificationAction("Restock").Label(words.Label("restock")))

	toast := low.localized(i18n.WithLocale(t.Context(), "vi"))
	if *toast.Body != "Còn 5 trong kho" || toast.Actions[0].Label != "Nhập thêm" || toast.Actions[0].Name != "restock" {
		t.Errorf("the notification reads %q with %+v in vi", *toast.Body, toast.Actions[0])
	}
	if toast := low.Toast(i18n.WithLocale(t.Context(), "vi")); *toast.Body != "Còn 5 trong kho" || toast.Actions[0].Label != "Nhập thêm" {
		t.Errorf("its toast reads %q with %+v in vi", *toast.Body, toast.Actions[0])
	}
	if toast := low.Toast(t.Context()); *toast.Body != "5 left in stock" || toast.Actions[0].Label != "Restock" {
		t.Errorf("its toast reads %q with %+v in en", *toast.Body, toast.Actions[0])
	}
}
