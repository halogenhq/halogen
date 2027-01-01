<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Halogen\Schema\CustomIcon;
use Halogen\Schema\Icon;

/** A button of the login page that logs a user in with their account elsewhere, by the name of its Socialite driver. */
final class SocialProvider
{
    public private(set) ?string $label = null;

    public private(set) Icon|CustomIcon|null $icon = null;

    /** @var list<string> */
    public private(set) array $scopes = [];

    /** @var array<string, string> */
    public private(set) array $parameters = [];

    private function __construct(public readonly string $name) {}

    public static function make(string $name): self
    {
        return new self($name);
    }

    public function label(string $label): self
    {
        $this->label = $label;

        return $this;
    }

    public function icon(Icon|CustomIcon $icon): self
    {
        $this->icon = $icon;

        return $this;
    }

    /**
     * Asks the provider for more than Socialite does.
     *
     * @param  list<string>  $scopes
     */
    public function scopes(array $scopes): self
    {
        $this->scopes = $scopes;

        return $this;
    }

    /**
     * Sends these parameters with the user to the provider, as Socialite's `with()` does.
     *
     * @param  array<string, string>  $parameters
     */
    public function with(array $parameters): self
    {
        $this->parameters = $parameters;

        return $this;
    }
}
