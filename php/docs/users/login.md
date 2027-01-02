# Login

Change the login form, log out idle users, limit failed logins, or send guests to a login page of your own.

## Introduction

Every panel has a login page at `/login` under its own address, such as `/admin/login`. You don't have to turn anything on:

```php title="app/Providers/AdminPanelProvider.php" preview="A login form with an Email address field, a Password field with a button that reveals it, and a Remember me checkbox."
->accessFor('open-admin');
```

A guest who asks for a page of the panel sees the login page first. Once logged in, they land on the page they asked for. You may also [open some pages to guests](authorization.md#guest-access).

If the login fails, the form answers "Your login details are wrong. Check them and try again." The message is the same for a wrong password, an unknown address and someone whom your [access rule](index.md#panel-access) refuses. While `APP_DEBUG` is on, the form says so when the password is right and only your rule refuses the user.

Password managers can fill in the form, and it works before the page's JavaScript has loaded.

As you add features, their links appear on the page. [Password Reset](password-reset.md) adds "Forgot password?", [Registration](registration.md) adds "Sign up", and [Social Login](social-login.md) adds a button for each provider.

## Logging in with a username

By default, users log in with their email address. If your team uses something shorter, choose another column. Each login must name one user, so make the column unique in its migration, as in `$table->string('username')->unique()`.

Name it with the panel's `loginField` method:

```php title="app/Providers/AdminPanelProvider.php" preview="A login form with a Username field in place of the email address, a Password field and a Remember me checkbox."
->loginField('username');
```

The form then shows a "Username" field.

If your panel has a [registration page](registration.md), add the field there too. Without it, the panel's [test](../testing/index.md#starting-the-panel) fails, and the panel shows an error while `APP_DEBUG` is on. The `make:halogen-user` command asks for the username of each user it creates.

## Staying logged in

A user who checks "Remember me" stays logged in after they close the browser, for up to 400 days. You may shorten this where your application sets up its session:

Set `remember` on your guard in `config/auth.php`, in minutes. For example, `'remember' => 43200` keeps a user logged in for 30 days.

"Remember me" doesn't skip the user's [second factor](multi-factor-authentication.md) when they come back.

To leave, a user chooses "Log out" in the user menu, which sends a `POST` request to `/admin/logout`.

## Logging out idle users

Someone may leave their desk with the panel open. You may log out a user who hasn't done anything for a while using the `idleTimeout`, in seconds, method:

```php title="app/Providers/AdminPanelProvider.php"
->idleTimeout(15 * 60);
```

One minute before the end, a dialog asks "Still there?" and counts down the seconds. The user may stay logged in or log out. If they do nothing, the panel shows its login page, which says why. Their other devices stay logged in.

Opening a page, saving, searching, typing and moving the pointer all count as activity. What a page loads by itself doesn't, such as the bell or a widget that refreshes. A user with several tabs stays logged in as long as they work in one of them.

The browser reports typing at most once a minute, so a login can end up to a minute after the limit.

:::warning
The logout drops what the user hasn't saved, since the record must not stay on the screen. The dialog says so. A form that [saves by itself](../forms/drafts-and-autosave.md) keeps what it saved.
:::

### Choosing a limit

By default, a panel has no limit of its own, and only [`SESSION_LIFETIME`](../production/deployment.md#sharing-sessions-between-servers) ends a login. These are common recommendations:

| Source | Limit |
|---|---|
| [OWASP](https://cheatsheetseries.owasp.org/cheatsheets/Session_Management_Cheat_Sheet.html#session-expiration), for an application where much is at stake | 2 to 5 minutes |
| OWASP, for one with a low risk | 15 to 30 minutes |
| [NIST SP 800-63B](https://pages.nist.gov/800-63-4/sp800-63b.html), for a login with two factors (AAL2) | 1 hour at most |
| NIST SP 800-63B, for its highest level (AAL3) | 15 minutes at most |

The limit is at least two minutes, and at most `SESSION_LIFETIME`, which would end the login first. With another one, the panel shows an error.

### What else a limit changes

- The login form has no "Remember me", which would undo the limit. A user whom only that checkbox brings back logs in again.
- When you turn the limit on, the users who are logged in may have to log in once more.
- The next person at the computer may be someone else, so the login after an idle logout opens the panel's first page and not the page that was left.
- Your panels share a login. Work in one of them counts for the others, and each has its own limit. The other pages of your application don't count, and their login ends with the panel's.
- [Access tokens](../ai-and-api/access-tokens.md) and connected apps keep working.

Halogen dispatches `LoggedOutForInactivity` when the browser of such a user next opens a page. A browser that never comes back sends none.

## Limiting how long a login lasts

Someone who works all day is never idle, so their login doesn't end. You may end every login after a set time, however busy the user is, using the `loginLifetime`, in seconds, method:

```php title="app/Providers/AdminPanelProvider.php"
->loginLifetime(8 * 3600);
```

One minute before the end, a dialog says that the login is about to end. The user may close it, save their work and log in again. The login page says why they were logged out.

The time counts from the login, and nothing moves it, not even [confirming a password](profile.md#what-counts-as-a-confirmation). The limit is at least two minutes. It may be longer than `SESSION_LIFETIME`, which only ends a login that nobody uses. These are common recommendations:

| Source | Limit |
|---|---|
| [OWASP](https://cheatsheetseries.owasp.org/cheatsheets/Session_Management_Cheat_Sheet.html#session-expiration), for an application that someone uses all day at work | 4 to 8 hours |
| [NIST SP 800-63B](https://pages.nist.gov/800-63-4/sp800-63b.html), for a login with two factors (AAL2) | 24 hours at most |
| NIST SP 800-63B, for its highest level (AAL3) | 12 hours at most |

A panel may have both limits. Like the idle one, this limit [takes "Remember me" away](#what-else-a-limit-changes), and the next login opens the panel's first page. Halogen dispatches `LoginExpired` when the browser of such a user next opens a page.

## Hiding what is typed

A button in the password field shows the password as it is typed. If your team works at a shared counter, you may remove it using `withoutRevealablePasswords`:

```php title="app/Providers/AdminPanelProvider.php" preview="The login form without the button that reveals the password."
->withoutRevealablePasswords();
```

This covers every password field that Halogen adds: on the login, registration and password reset pages, and in the password section of the profile.

## Limiting failed logins

Halogen slows down anyone who guesses passwords. It counts failed logins in two ways, and allows five a minute for each:

- **One login from one network.** You can't change this limit. Capital letters, accents, and spaces before or after don't make it a different login.
- **One network, whatever the login.** If your whole warehouse shares a connection, you may raise this one.

A network is one IPv4 address, or one `/64` block of IPv6 addresses.

Use `loginRateLimit` to change the second limit. Here a network may fail ten times a minute:

```php title="app/Providers/AdminPanelProvider.php"
->loginRateLimit(10);
```

Over the limit, the form says how many seconds to wait, and even the right password is refused until then. A successful login clears the count of that login, and leaves the failures of the network. A refused [passkey](multi-factor-authentication.md) only counts for the network, because it names no login.

:::warning
Behind a load balancer, all your users may seem to share one address, and one of them can lock out the others. Tell your application which proxies to trust, so that `$request->ip()` gives the address of the user.
:::

## Making every login take as long

Checking a password takes time. If the panel answered faster for an unknown address, a stranger could tell which ones have an account. This is why an answer that depends on the account takes at least 500 milliseconds.

If your server needs longer to check a password, raise the time using `timebox`, in milliseconds:

```php title="app/Providers/AdminPanelProvider.php"
->timebox(800);
```

Choose a time longer than your slowest login. A login that takes longer is answered as soon as it is ready. With less than one millisecond, the method throws an exception.

The same time applies to logging in with a passkey and to asking for a [password reset link](password-reset.md).

## Changing the login form

You may add to the form, or arrange it your own way. Extend `Halogen\Accounts\Login`, whose `login`, `password` and `remember` methods give you the panel's own fields, and return the form you want. This page starts with a notice for people who came here by mistake:

```php title="app/Admin/Pages/TeamLogin.php" preview="The login form under an information notice for the team of the shop, which says Ask an admin for an account."
use Halogen\Accounts\Login;
use Halogen\Eloquent\Columns;
use Halogen\Form\Callout;
use Halogen\Form\Form;
use Halogen\Schema\Status;

final class TeamLogin extends Login
{
    public function form(Columns $columns): Form
    {
        return Form::make([
            Callout::make('For the shop\'s team')->description('Ask an admin for an account.')->status(Status::Info),
            $this->login($columns),
            $this->password($columns),
            $this->remember($columns),
        ])->columns(1);
    }
}
```

Pass the page to your panel using the `login` method:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\Pages\TeamLogin;

->login(TeamLogin::class);
```

You may also place the fields one by one. This form puts the address and the password in a section, with a hint about which address to use:

```php title="app/Admin/Pages/TeamLogin.php" preview="A section headed Your account with the Email address and Password fields, a line under the address saying The address your invitation went to, and Remember me below the section."
use Halogen\Accounts\Login;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Section;

final class TeamLogin extends Login
{
    public function form(Columns $columns): Form
    {
        return Form::make([
            Section::make('Your account')->schema([
                $this->login($columns)->helperText('The address your invitation went to.'),
                $this->password($columns),
            ]),
            $this->remember($columns),
        ])->columns(1);
    }
}
```

Every form needs the login and the password. If one is missing, the panel's [test](../testing/index.md#starting-the-panel) fails, and the panel shows an error while `APP_DEBUG` is on. The message says which. You may leave out "Remember me". Give the form one column with `columns(1)`, since the page is narrow.

### Asking for something else

You may also ask for something of your own. Name each field with `$columns->input()`, beside the panel's fields. Here each user confirms that the account is theirs, and `accepted` refuses the login until they check the box:

```php title="app/Admin/Pages/TeamLogin.php" preview="The login form with a second checkbox below Remember me, labelled I am using my own team account."
use Halogen\Accounts\Login;
use Halogen\Eloquent\Columns;
use Halogen\Form\Checkbox;
use Halogen\Form\Form;

final class TeamLogin extends Login
{
    public function form(Columns $columns): Form
    {
        return Form::make([
            $this->login($columns),
            $this->password($columns),
            $this->remember($columns),
            Checkbox::make($columns->input('acknowledges_team_account'))->label('I am using my own team account')->accepted(),
        ])->columns(1);
    }
}
```

Don't name a field `password`, `remember` or like the login column, because the panel uses these names.

### Checking the request first

You may refuse a login before Halogen looks at the password. Use the page's `authenticate` method and throw a `ValidationException` with a message for a field. This store only accepts logins from its own two networks:

```php title="app/Admin/Pages/TeamLogin.php" preview="The login form after a login from elsewhere, with the message Log in from the office or the warehouse under the Email address field."
use Halogen\Accounts\Login;
use Halogen\Action\Input;
use Illuminate\Http\Request;
use Illuminate\Validation\ValidationException;

final class TeamLogin extends Login
{
    // The office's and the warehouse's addresses.
    private const array SHOP_NETWORK = ['203.0.113.10', '203.0.113.20'];

    public function authenticate(Request $request, Input $data): void
    {
        if (! in_array($request->ip(), self::SHOP_NETWORK, true)) {
            throw ValidationException::withMessages(['email' => 'Log in from the office or the warehouse.']);
        }
    }
}
```

This check runs once the fields are valid. Read the values of your own fields from the request. Each refusal counts as a failed login.

### Ignoring capitals in the address

Halogen looks for the address as the user typed it. On PostgreSQL and SQLite, `Ana@Example.com` doesn't find an account that you saved as `ana@example.com`. If you save every address in lowercase, turn what the user types into lowercase too, using `dehydrateStateUsing` on the login field:

```php title="app/Admin/Pages/TeamLogin.php"
use Halogen\Accounts\Login;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Illuminate\Support\Str;

final class TeamLogin extends Login
{
    public function form(Columns $columns): Form
    {
        return Form::make([
            $this->login($columns)->dehydrateStateUsing(fn (string $email): string => Str::lower($email)),
            $this->password($columns),
            $this->remember($columns),
        ])->columns(1);
    }
}
```

Halogen looks for the account with the changed value. Check your users table first, because an account that you saved with capitals can't log in through this form. If your panel [resets passwords](password-reset.md#changing-the-forms), change the address in the form that asks for a link in the same way.

## Logging in without a password

If your team logs in with a [social login](social-login.md) or a [passkey](multi-factor-authentication.md#sign-in-with-a-passkey), you may leave out the password form using the `withoutPasswordLogin` method:

```php title="app/Providers/AdminPanelProvider.php"
use Halogen\Accounts\SocialProvider;

->socialLogin([SocialProvider::make('github')])
->withoutPasswordLogin();
```

The login page then only shows the other buttons, and the server refuses a password that someone sends anyway. This changes four other things:

- The [profile](profile.md) has no section to change the password.
- When the panel asks a user to [confirm it's them](profile.md#what-counts-as-a-confirmation), they use their second factor. Without one, they log in again. This also applies before they delete their account or change their email address.
- A form that [asks for the current password](profile.md#asking-for-the-current-password) leaves that field out, and asks for the same confirmation.
- If the page has no button to show, such as while the keys of the provider are missing, it tells the user to ask an administrator.

The panel can't have a [registration page](registration.md) or a [password reset](password-reset.md), because both ask for a password. It also needs its own login page, without a form of yours, and at least one other way to log in. If one of these is wrong, the panel shows an error, and the message says what to remove.

:::warning
Your panel shares its users and sessions with the rest of your application. A user who logs in with a password on another page of it is logged in to the panel too, and so is one who logs in to another panel. Turn off the password there as well.
:::

[Laravel Fortify](https://laravel.com/docs/13.x/fortify) has a login route of its own, even if you don't show a form for it.

The page about [company login](company-login.md) shows a whole setup, with a way in for the day your provider is down.

## Using your application's login page

Your application may already have a login page of its own. Turn off the panel's page using `withoutLogin`:

```php title="app/Providers/AdminPanelProvider.php"
->withoutLogin();
```

Guests then go to the login page of your application. Name its route `login`, so that Halogen can find it.

When your page has checked who the user is, log them in with `Auth::login`. Then return `redirect()->intended('/admin')`, which sends them back to the page they asked for.

Your access rule, [email verification](registration.md#email-verification) and second factors still apply. [Social login](social-login.md) and logging in with a passkey need the panel's own login page.

## Listening for logins

You may keep a record of logins, or warn a user about one, by listening for an event. The panel logs users in through your application's guard, so you listen for Laravel's own, in `Illuminate\Auth\Events`:

- `Login` after a login, once the user has passed any second factor. Its `remember` property says whether the user checked "Remember me".
- `Logout` after they leave.
- `Failed` when the login form or a [social login](social-login.md) refuses someone.
- `Lockout` when one of these two is over a limit.

Halogen adds two in `Halogen\Events`: `LoggedOutForInactivity` after the panel [logged out an idle user](#idle-timeout), and `LoginExpired` after it ended [a login that lasted too long](#login-lifetime).

## Available methods

These are the methods of the panel:

| Option | Method | Does |
|---|---|---|
| Login column | `loginField` | Choose the column users log in with. |
| Idle logout | `idleTimeout` | Log out a user who does nothing for this long. |
| Login lifetime | `loginLifetime` | End a login after this long. |
| Reveal button | `withoutRevealablePasswords` | Remove the button that shows a password. |
| Network limit | `loginRateLimit` | Set how many logins may fail from one network. |
| Answer time | `timebox` | Set the least time a login takes. |
| Login page | `login` | Use a form of your own. |
| No password | `withoutPasswordLogin` | Leave out the password form. |
| Other login page | `withoutLogin` | Send guests to your application's page. |

A login page of your own has these:

| Option | Method | Does |
|---|---|---|
| Page | `Login` | Declare the page. |
| Extra fields | `$columns->input()` | Declare fields of your own. |
| Form | `form` | Arrange the fields. |
| Check | `authenticate` | Refuse a login before the password is checked. |
