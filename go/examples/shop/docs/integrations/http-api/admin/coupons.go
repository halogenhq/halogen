package admin

import (
	"time"

	"go.laravel.com/model"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/api"

	"shop/models"
)

// Coupon is a discount code that the marketing platform issues.
type Coupon struct {
	model.Model

	ID         int64     `json:"id"`
	Code       string    `json:"code"`
	PercentOff int32     `json:"percent_off"`
	CreatedAt  time.Time `json:"created_at"`
	UpdatedAt  time.Time `json:"updated_at"`
}

//#region integrations/http-api/10

// CouponCode is what a script reads of a coupon.
type CouponCode struct {
	Code       string `json:"code"`
	PercentOff int32  `json:"percent_off"`
}

// IssuedCoupon is what the marketing platform sends for a coupon.
type IssuedCoupon struct {
	Code       string `json:"code"`
	PercentOff int32  `json:"percent_off"`
}

// Rules are the coupon's own: a short code, and a discount of 1 to 90 percent.
func (c *IssuedCoupon) Rules() validation.Rules {
	return validation.For(c,
		rule.Field(&c.Code, rule.Required, rule.Max(20)),
		rule.Field(&c.PercentOff, rule.Required, rule.Min(1), rule.Max(90)),
	)
}

// Coupons are issued by the marketing platform, and nobody edits one in the
// panel, so the resource has no pages.
func Coupons() *Resource[Coupon] {
	return couponPanels.NewResource[Coupon]().
		Policy(couponPolicy).
		Representation(func(c *Coupon) CouponCode {
			return CouponCode{Code: c.Code, PercentOff: c.PercentOff}
		}).
		Input(func(issued IssuedCoupon, c *Coupon) {
			c.Code, c.PercentOff = issued.Code, issued.PercentOff
		}).
		API(func(*Coupon) *api.Access { return api.NewReadAccess().Create().Update() })
}

//#endregion integrations/http-api/10

var couponPanels = halogen.For[models.User]()

var couponPolicy = halogen.Policy[Coupon, models.User]{}
