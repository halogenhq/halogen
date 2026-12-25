<?php

declare(strict_types=1);

namespace Halogen\Security;

/**
 * What a panel lets a browser load, keep and send at once.
 *
 * @internal
 */
final class SecuritySettings
{
    public ContentSecurityPolicy $contentSecurityPolicy;

    public ?SessionLock $sessionLock;

    public bool $encryptsHistory = true;

    public bool $allowsPublicFilesDisk = false;

    public function __construct()
    {
        $this->contentSecurityPolicy = new ContentSecurityPolicy;
        $this->sessionLock = new SessionLock;
    }
}
