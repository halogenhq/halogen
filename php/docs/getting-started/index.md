# Getting Started

See what a Halogen panel looks like, choose where to start and run the example store.

## Introduction

Open-source admin panels for Laravel. Describe a form and a table for a model. Halogen gives you the pages, and your policies decide who can use them.

You write the panel in PHP, inside your own application. You only write frontend code if you want a component of your own.

Most panels start with a **resource**, which gives one model its pages: a list, and a form to create and edit records. This one lists customers:

```php title="app/Admin/CustomerResource.php" preview="A list of three customers with their email under the name and how many orders each has placed."
use App\Models\Customer;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Customer> */
class CustomerResource extends Resource
{
    public function recordTitle(Columns $customer): Column
    {
        return $customer->name;
    }

    public function form(Columns $customer): Form
    {
        return Form::make([
            TextInput::make($customer->name)->required()->maxLength(255),
            TextInput::make($customer->email)->email()->required()->unique(),
            TextInput::make($customer->country)->required()->maxLength(100),
        ]);
    }

    public function table(Columns $customer): Table
    {
        return Table::make([
            TextColumn::make($customer->name)->description($customer->email)->sortable()->searchable(),
            TextColumn::count($customer->orders)->label('Orders')->sortable(),
        ]);
    }
}
```

Your team can search and sort this list, and the form checks what they type. The columns come from your model, so a typo or a wrong type is found by PHPStan, as you open the page yourself, or by the test of your panel, before your team sees it.

## Where to start

- **You have an application already.** [Install Halogen](installation.md), then follow the [quickstart](quickstart.md) to add your first resource.
- **You want to learn by building.** The [tutorial](../tutorial/catalog.md) builds the admin of a small store called Shop, from an empty application to a deployed panel.
- **You know Filament.** [Coming from Filament](coming-from-filament.md) shows what is the same and what isn't.
- **You work with a coding agent.** [Install the skill](ai-coding-agents.md), so it reads the docs of the version you use.

To see what happens behind a page, read [How It Works](how-it-works.md).

## Try the example store

![The orders list of Shop, with customer names and shipping actions.](../../art/orders-light.webp)

Shop is the application that the tutorial builds, and most examples in these docs come from it. The finished store also has a few things that the tutorial leaves out, such as customer imports and stock alerts.

:::warning
The commands below use `migrate:fresh`, which drops every table first. Use a database that holds nothing you need.
:::

Start by cloning the repository:

```sh
git clone https://github.com/halogenhq/halogen
```

Shop runs on SQLite, so there is no database server to set up. Install its packages, create the tables with some sample data, then start the server:

```sh
cd halogen/php/examples/shop
composer install
cp .env.example .env
php artisan key:generate
touch database/database.sqlite
php artisan migrate:fresh --seed
php artisan serve --port=8080
```

Open `http://localhost:8080/admin` and log in as one of these users. The password is `password` for both:

- Olivia, an admin, with `admin@example.com`
- Sam, a member of the staff, with `staff@example.com`

Open a product as each of them. Olivia sees a **Cost** field and Sam doesn't, because the policy hides it from the staff.

For a larger example, look at The Forge, the admin of a software magazine. Its [README](https://github.com/halogenhq/halogen/blob/main/php/examples/demo/README.md) explains how to run it.

## If you're new to Laravel

Halogen builds on three parts of Laravel, so read about them first:

- [Migrations](https://laravel.com/docs/13.x/migrations) create your tables.
- [Models](https://laravel.com/docs/13.x/eloquent) give you the columns to build forms and tables from.
- [Policies](https://laravel.com/docs/13.x/authorization) decide who may see and change a record.
