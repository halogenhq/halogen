package barcodes

import (
	"context"
	"strings"

	"go.laravel.com/lang"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"
)

// Format is how a code is drawn, and so which characters it takes.
type Format string

const (
	// Code128 takes letters without accents, digits and signs.
	Code128 Format = "code_128"
	// EAN13 takes 13 digits, as on most products in a shop.
	EAN13 Format = "ean_13"
	// EAN8 takes 8 digits, for a small package.
	EAN8 Format = "ean_8"
	// UPCA takes 12 digits, as on products in North America.
	UPCA Format = "upc_a"
	// UPCE takes 8 digits, the short form of a UPC-A that has zeros.
	UPCE Format = "upc_e"
	// ITF14 takes 14 digits, as on a box of products.
	ITF14 Format = "itf_14"
	// Code39 takes capital letters, digits, spaces and the signs - . $ / + %.
	Code39 Format = "code_39"
	// QRCode takes any text.
	QRCode Format = "qr_code"
	// DataMatrix takes any text, for a small label.
	DataMatrix Format = "data_matrix"
)

// ValidBarcode requires a text that format can hold, with its check digit,
// in a request of your own. [Barcode.Input] has the rule already:
//
//	rule.Field(&in.Barcode, rule.Required, barcodes.ValidBarcode(barcodes.EAN13))
func ValidBarcode(format Format) validation.Rule {
	return rule.Func(func(ctx context.Context, field validation.Field) error {
		if problem := format.problem(ctx, field.String()); problem != "" {
			return field.Fail(problem)
		}

		return nil
	})
}

var digitsOf = map[Format]int{EAN13: 13, EAN8: 8, UPCA: 12, UPCE: 8, ITF14: 14}

// problem returns why f can't hold code, as a validation message, or "".
func (f Format) problem(ctx context.Context, code string) string {
	if digits, ok := digitsOf[f]; ok {
		switch {
		case len(code) != digits || !holdsOnly(code, "0123456789"):
			return lang.Get(ctx, "The :attribute field must be :count digits.", "count", digits)
		case f == UPCE && code[0] > '1':
			return lang.Get(ctx, "The :attribute field must start with 0 or 1.")
		case f == UPCE && !isChecked(expanded(code)), f != UPCE && !isChecked(code):
			return lang.Get(ctx, "The check digit of the :attribute field is wrong. Compare each digit with the code.")
		}

		return ""
	}
	switch {
	case f == Code128 && strings.ContainsFunc(code, func(r rune) bool { return r < ' ' || r > '~' }):
		return lang.Get(ctx, "The :attribute field may hold only letters without accents, digits and signs.")
	case f == Code39 && !holdsOnly(code, "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ -.$/+%"):
		return lang.Get(ctx, "The :attribute field may hold only capital letters, digits, spaces and the signs - . $ / + %.")
	case f == QRCode && len(code) > 2331, f == DataMatrix && len(code) > 1554:
		return lang.Get(ctx, "The :attribute field is too long for its code.")
	}

	return ""
}

func holdsOnly(code, characters string) bool {
	return !strings.ContainsFunc(code, func(r rune) bool { return !strings.ContainsRune(characters, r) })
}

// isChecked reports whether the last digit is the one that GS1's rule gives
// for the others: every second digit from it counts three times.
func isChecked(digits string) bool {
	sum := 0
	for at := range len(digits) {
		digit := int(digits[len(digits)-1-at] - '0')
		if at%2 == 1 {
			digit *= 3
		}
		sum += digit
	}

	return sum%10 == 0
}

// expanded returns the UPC-A of a UPC-E, which leaves out four or five zeros
// and has the check digit of the long one.
func expanded(code string) string {
	var middle string
	switch last := code[6]; {
	case last <= '2':
		middle = code[1:3] + string(last) + "0000" + code[3:6]
	case last == '3':
		middle = code[1:4] + "00000" + code[4:6]
	case last == '4':
		middle = code[1:5] + "00000" + code[5:6]
	default:
		middle = code[1:6] + "0000" + string(last)
	}

	return code[:1] + middle + code[7:]
}
