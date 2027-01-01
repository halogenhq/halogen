<?php

declare(strict_types=1);

namespace Halogen\Webhooks\Tests;

use Halogen\Webhooks\Delivery;
use Halogen\Webhooks\DeliveryResource;
use Halogen\Webhooks\Endpoint;
use Halogen\Webhooks\EndpointResource;
use Illuminate\Support\Facades\Exceptions;
use Illuminate\Support\Facades\Http;

final class TenantsTest extends TestCase
{
    protected const string PANEL = NewsroomPanelProvider::class;

    private Publication $forge;

    private Publication $anvil;

    protected function setUp(): void
    {
        parent::setUp();
        $this->forge = Publication::query()->create(['name' => 'The Forge']);
        $this->anvil = Publication::query()->create(['name' => 'The Anvil']);
        $this->actingAs(Member::who(sees: true, manages: true));
    }

    public function test_the_plugin_conforms(): void
    {
        $this->assertPluginConforms('webhooks', panel: 'newsroom');
        $this->assertPanelBoots('newsroom');
    }

    public function test_an_event_reaches_the_webhooks_of_its_tenant_alone(): void
    {
        Http::fake();
        $own = $this->webhook(['issue.sent'], tenant: "Publication:{$this->forge->id}");
        $other = $this->webhook(['issue.sent'], tenant: "Publication:{$this->anvil->id}");

        IssueSent::dispatch($this->forge);

        Http::assertSentCount(1);
        $this->assertSame($own->id, Delivery::query()->sole()->endpoint_id);
        $panel = $this->panel('newsroom', $this->forge);
        $panel->resource(EndpointResource::class)->index()->assertProp('records.total', 1);
        $panel->resource(EndpointResource::class)->show($other)->assertNotFound();
        $panel->resource(DeliveryResource::class)->index()->assertProp('records.total', 1);
        $this->panel('newsroom', $this->anvil)->resource(DeliveryResource::class)->index()->assertProp('records.total', 0);
    }

    public function test_an_event_that_names_no_tenant_reaches_nobody(): void
    {
        Exceptions::fake();
        Http::fake();
        $this->webhook(tenant: "Publication:{$this->forge->id}");

        PostPublished::dispatch(7, 'Hello');

        Http::assertNothingSent();
        Exceptions::assertReportedCount(1);
    }

    public function test_a_new_webhook_belongs_to_the_tenant_of_its_page(): void
    {
        $this->panel('newsroom', $this->anvil)->resource(EndpointResource::class)
            ->store(['name' => 'Partner', 'url' => self::PARTNER, 'event_names' => ['issue.sent'], 'is_active' => true])->assertRedirect();

        $this->assertSame("Publication:{$this->anvil->id}", Endpoint::query()->sole()->tenant);
    }
}
