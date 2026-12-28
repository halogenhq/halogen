<?php

declare(strict_types=1);

namespace Halogen\Form;

use Halogen\Schema\AiAccess as Schema;

/**
 * The user's AI access, where their profile places it: the personal access tokens, with New token and Revoke, and the
 * apps that they connected. A panel without `accessTokens()` and `oauth()` shows nothing there.
 */
final class AiAccess extends Layout
{
    use TakesPlace;

    private function __construct() {}

    public static function make(): self
    {
        return new self;
    }

    /** @internal */
    protected function draw(array $children, ShownForm $form): Schema
    {
        return new Schema(visibility: $this->shown->toSchema(), columnOrder: $this->columnOrder, columnSpan: $this->columnSpan, columnStart: $this->columnStart);
    }
}
