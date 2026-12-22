package halogen

import (
	"testing"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/langtest"
)

func TestANotificationReadsInTheLocaleOfTheRequestThatSendsIt(t *testing.T) {
	words := langtest.Words{"5 left in stock": "Còn 5 trong kho", "Restock": "Nhập thêm", "Order more": "Đặt thêm"}
	low := NewNotification("Pulse Sport Earbuds").
		Body(i18n.LabelOf("5 left in stock")).
		Actions(NewNotificationAction("Restock").Label("Restock"), NewNotificationAction("Order more"))

	toast := low.localized(words.In(t, "vi"))
	if *toast.Body != "Còn 5 trong kho" || toast.Actions[0].Label != "Nhập thêm" || toast.Actions[0].Name != "restock" {
		t.Errorf("the notification reads %q with %+v in vi", *toast.Body, toast.Actions[0])
	}
	// An action that a catalog labels is named by its en words.
	if toast.Actions[1].Label != "Đặt thêm" || toast.Actions[1].Name != "order-more" {
		t.Errorf("the catalog's action reads %+v in vi", toast.Actions[1])
	}
	if toast := low.Toast(words.In(t, "vi")); *toast.Body != "Còn 5 trong kho" || toast.Actions[0].Label != "Nhập thêm" || toast.Actions[1].Label != "Đặt thêm" {
		t.Errorf("its toast reads %q with %+v in vi", *toast.Body, toast.Actions)
	}
	if toast := low.Toast(t.Context()); *toast.Body != "5 left in stock" || toast.Actions[0].Label != "Restock" || toast.Actions[1].Label != "Order more" {
		t.Errorf("its toast reads %q with %+v in en", *toast.Body, toast.Actions)
	}
}
