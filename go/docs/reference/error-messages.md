# Error Messages

Read the report of a panel that doesn't start, and the errors you see while you write its code.

## Introduction

Halogen checks your panel before anyone opens it. If something can't work, a message names the part and what is wrong with it. This page shows how to read these messages.

Suppose the form of an order lets your team choose a customer. Halogen checks this field at three moments:

- **When you compile.** The compiler knows the type of the column, so it refuses a switch for a text column.
- **When the application starts.** Halogen knows every resource of the panel, so it tells you if none manages the customers.
- **When a request arrives.** Only then is the user known, so Halogen checks which customers they may choose.

The last check has no message. If a field is missing for one user, look at [who may see it](../users/authorization.md#field-authorization), and [test the form](../testing/resources.md#testing-permissions) as that user.

## Reading the report

If the panel can't start, you get every problem at once. Each line describes one problem, and most end with what to do about it:

```text
laravel: the package *halogen.Panel[shop/models.User]: admin/panel.go:18: halogen: the Storefront navigation item leads nowhere: set its URL or URLFunc
admin/tags.go:16: halogen: the admin panel's Labels resource: its slug "Labels" isn't in kebab case: set one with Slug, such as "labels"
```

`laravel.New` returns this report. A line starts with the file and the line number to change, which is that of a constructor, such as `navigation.NewItem` or `NewResource`. If a function of yours makes the same field for several forms, the line is in that function, and the rest of the message says which resource uses it. A mistake in a setting of the panel gives the line of that setting.

Fix them all, then start the application again.

The installer writes a test that starts the panel. It shows you the same report before you deploy:

```go title="tests/panel_test.go"
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/admin"
)

func TestThePanelBoots(t *testing.T) {
	halogentest.AssertPanelBoots(t, admin.Panel())
}

```

This test checks everything you declare, with the plugins you added. It doesn't look at your disks, your public files or your environment, and it doesn't run a plugin's `Install`. Those are checked when the whole application starts, so keep a test that opens a page too.

## Compile errors

The compiler catches a field that doesn't fit its column. Here, the switch fits, because `Featured` is a `bool`:

```go title="admin/products.go"
form.NewToggle(&p.Featured).HelperText("Shown on the store's home page."),
```

If you pass `&p.Name` instead, which is text, you see this:

```text
cannot use &p.Name (value of type *string) as *bool value in argument to form.NewToggle
```

Use `form.NewTextInput(&p.Name)` for the name. Go can't check everything when it compiles. For example, a column of another model and a misspelled `schema.Operation` both compile. You see those in the report when the application starts.
