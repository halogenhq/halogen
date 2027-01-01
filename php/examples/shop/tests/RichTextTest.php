<?php

declare(strict_types=1);

use App\Admin\CategoryResource;
use App\Admin\CustomerResource;
use App\Admin\OrderItemResource;
use App\Admin\ProductResource;
use App\Admin\TagResource;
use App\Enums\ProductStatus;
use App\Enums\Role;
use App\Mail\NewsletterIssue;
use App\Mail\OrderMessage;
use App\Models\Customer;
use App\Models\Order;
use App\Models\Product;
use Docs\Policies\OrderPolicy;
use Docs\RichText;
use Halogen\Action\HasDefinition;
use Halogen\Action\Page;
use Halogen\Declarations;
use Halogen\Eloquent\Columns;
use Halogen\Http\ActionSchema;
use Halogen\Http\ResourceActions;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\HtmlString;
use Tests\ActionSampleResource;

use function Pest\Laravel\actingAs;

it('shows a product card, and nothing once the product is gone', function () {
    $product = Product::query()->where('status', ProductStatus::Active)->firstOrFail();

    expect((string) new RichText\ProductCard($product->id)->render()->toHtml())->toContain("<h3>{$product->name}</h3>")
        ->and(new RichText\Previewed\ProductCard($product->id)->preview()->toHtml())->toContain("<strong>{$product->name}</strong>")
        ->and(new RichText\ProductCard(0)->render()->toHtml())->toBe('')
        ->and(RichText\ProductCard::form(new Columns(RichText\ProductCard::class))->fields)->toHaveCount(1);
});

it('fills in the merge tags of an email', function () {
    $order = Order::query()->firstOrFail();
    $order->customer?->forceFill(['name' => 'Ada <b>Lovelace'])->save();

    $text = '<p>Hi <span data-type="mergeTag" data-id="first_name"></span>, about <span data-type="mergeTag" data-id="order_number"></span>.</p>';
    $mail = new OrderMessage($order->refresh(), $text);

    expect($mail->content()->htmlString)->toContain('Hi Ada, about '.$order->number);
});

it('puts the HTML of an order\'s items in place of their merge tag', function () {
    $order = Order::query()->firstOrFail();
    $text = '<p>Order <span data-type="mergeTag" data-id="order_number"></span>: <span data-type="mergeTag" data-id="items"></span></p>';

    $html = new RichText\OrderItemsMessage()->message($order, $text, new HtmlString('<strong>2 &times; Hat</strong>'))->toHtml();

    expect($html)->toContain("Order {$order->number}: <strong>2 &times; Hat</strong>");
});

it('fills in the merge tags of a subject', function () {
    $customer = Customer::query()->firstOrFail()->forceFill(['name' => 'Ada Lovelace', 'country' => 'Canada']);

    expect(new NewsletterIssue($customer, '{{first_name}}, news for {{ country }} and {{ city }}')->envelope()->subject)
        ->toBe('Ada, news for Canada and {{ city }}');
});

it('renders a description with what its editor may write', function () {
    $product = Product::query()->firstOrFail();
    $product->description = '<p>A <span data-color="brand">brand</span> <a href="sms:+123">text</a><script>alert(1)</script></p><aside data-tone="info"><p>Ships late.</p></aside>';

    $html = (string) new RichText\Storefront()->description($product)->toHtml();

    expect($html)->toContain('sms:+123')->toContain('<aside data-tone="info">')
        ->and(str_contains($html, 'script'))->toBeFalse();
});

it('asks for an email as the preview shows it', function (string $action) {
    /** @var class-string<HasDefinition<Model, *>> $action */
    Gate::policy(Order::class, OrderPolicy::class);
    actingAs(member(Role::Admin))->get('/admin/orders');
    $resource = ActionSampleResource::of($action);
    app(Declarations::class)->checkWithSchema([$resource, new CustomerResource, new ProductResource, new CategoryResource, new OrderItemResource, new TagResource]);
    $actions = decoded(app(ActionSchema::class)->of($resource, app(ResourceActions::class)->ofHeader($resource, Page::View)));

    expect(data_get($actions, '0.schema'))->toEqual(data_get(json_decode((string) file_get_contents(scene('forms/rich-editor/13')), associative: true), 'form.components'));
})->with([RichText\EmailCustomer::class]);
