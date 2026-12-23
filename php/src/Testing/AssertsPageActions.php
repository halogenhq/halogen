<?php

declare(strict_types=1);

namespace Halogen\Testing;

use Halogen\Action\BuiltinAction;
use Halogen\Action\HasDefinition;
use Halogen\Action\UrlAction;
use Halogen\Schema\PageComponent;
use PHPUnit\Framework\Assert;

/** What a test asserts of the header of a page beside the resources, a dashboard or a custom page among them. */
trait AssertsPageActions
{
    /** @param UrlAction|class-string<HasDefinition<*, *>|BuiltinAction>|string $action */
    public function assertPageActionVisible(UrlAction|string $action): self
    {
        return $this->assertHolds('page action', WireNames::action($action), $this->pageActions());
    }

    /** @param UrlAction|class-string<HasDefinition<*, *>|BuiltinAction>|string $action */
    public function assertPageActionHidden(UrlAction|string $action): self
    {
        return $this->assertLacks('page action', WireNames::action($action), $this->pageActions());
    }

    /** @param UrlAction|class-string<HasDefinition<*, *>|BuiltinAction>|string $action */
    public function assertPageActionDisabled(UrlAction|string $action, ?string $tooltip = null): self
    {
        $state = $this->pageAction($action);
        Assert::assertTrue($state['disabled'] ?? false, $this->told('should disable the page action ['.WireNames::action($action).']'));
        if ($tooltip !== null) {
            Assert::assertSame($tooltip, $state['tooltip'] ?? null);
        }

        return $this;
    }

    /** @param UrlAction|class-string<HasDefinition<*, *>|BuiltinAction>|string $action */
    public function assertPageActionEnabled(UrlAction|string $action): self
    {
        Assert::assertFalse($this->pageAction($action)['disabled'] ?? false, $this->told('should enable the page action ['.WireNames::action($action).']'));

        return $this;
    }

    /** @return array<mixed> */
    private function pageAction(UrlAction|string $action): array
    {
        $this->assertPageActionVisible($action);
        $state = $this->prop('actionStates.'.WireNames::action($action));

        return is_array($state) ? $state : [];
    }

    /** @return list<string> */
    private function pageActions(): array
    {
        $header = match (true) {
            $this->prop('page') !== null => 'page.headerActions',
            $this->prop('dashboard') !== null => 'dashboard.headerActions',
            PageComponent::tryFrom($this->component) === null => 'headerActions',
            default => null,
        };
        Assert::assertNotNull($header, $this->told('is no page beside the resources. For a page of a resource, use assertHeaderActionVisible() or assertHeaderActionHidden()'));

        return $this->shown($this->names($header));
    }
}
