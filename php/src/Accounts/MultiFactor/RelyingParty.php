<?php

declare(strict_types=1);

namespace Halogen\Accounts\MultiFactor;

use Halogen\PanelDefinition;
use Halogen\Tenancy\CurrentTenant;
use LogicException;
use Symfony\Component\Serializer\Normalizer\AbstractObjectNormalizer;
use Symfony\Component\Serializer\Normalizer\NormalizerInterface;
use Symfony\Component\Serializer\SerializerInterface;
use Throwable;
use Webauthn\AttestationStatement\AttestationStatementSupportManager;
use Webauthn\AttestationStatement\NoneAttestationStatementSupport;
use Webauthn\AuthenticatorAssertionResponse;
use Webauthn\AuthenticatorAssertionResponseValidator;
use Webauthn\AuthenticatorAttestationResponse;
use Webauthn\AuthenticatorAttestationResponseValidator;
use Webauthn\AuthenticatorSelectionCriteria;
use Webauthn\CeremonyStep\CeremonyStepManagerFactory;
use Webauthn\CredentialRecord;
use Webauthn\Denormalizer\WebauthnSerializerFactory;
use Webauthn\PublicKeyCredential;
use Webauthn\PublicKeyCredentialCreationOptions;
use Webauthn\PublicKeyCredentialDescriptor;
use Webauthn\PublicKeyCredentialParameters;
use Webauthn\PublicKeyCredentialRequestOptions;
use Webauthn\PublicKeyCredentialRpEntity;
use Webauthn\PublicKeyCredentialUserEntity;

/**
 * The application as WebAuthn knows it: the host of `app.url`, which passkeys belong to, and the origins whose pages may use
 * them: its own, and that of the tenant whose host the page is on. The request's own host is the visitor's to choose, so nothing here reads it.
 *
 * @internal
 */
final readonly class RelyingParty
{
    /** WebAuthn recommends five minutes. */
    public const int CEREMONY_SECONDS = 300;

    // ES256 and RS256, those that the validator knows.
    private const array ALGORITHMS = [-7, -257];

    private string $id;

    private string $origin;

    private SerializerInterface&NormalizerInterface $serializer;

    private CeremonyStepManagerFactory $steps;

    public function __construct(PanelDefinition $panel, CurrentTenant $tenant)
    {
        [$app, $origin] = self::of(config()->string('app.url'));
        [$host, $this->origin] = $panel->serving->domain === null ? [$app, $origin] : self::of($panel->url());
        // A panel on a subdomain takes the passkeys of the application's domain.
        $this->id = str_ends_with($host, ".{$app}") ? $app : $host;
        $attestations = new AttestationStatementSupportManager([new NoneAttestationStatementSupport]);
        $serializer = (new WebauthnSerializerFactory($attestations))->create();
        assert($serializer instanceof NormalizerInterface);
        $this->serializer = $serializer;
        $this->steps = new CeremonyStepManagerFactory;
        $this->steps->setAttestationStatementSupportManager($attestations);
        $own = $panel->tenancy->domain === null ? null : $tenant->get();
        $this->steps->setAllowedOrigins([$this->origin, ...($own === null ? [] : [self::of($panel->tenantServerUrl($own, ''))[1]])]);
    }

    /** Why passkeys can't work, or null where they can. */
    public static function problem(): ?string
    {
        if (! class_exists(PublicKeyCredential::class)) {
            return 'passkeys() needs the package that checks them: run `composer require web-auth/webauthn-lib`.';
        }
        try {
            self::of(config()->string('app.url'));
        } catch (LogicException $problem) {
            return $problem->getMessage();
        }

        return null;
    }

    /** @param list<PublicKeyCredentialDescriptor> $registered Those that the user has, which their devices then don't register again. */
    public function creation(string $challenge, string $handle, string $account, array $registered): PublicKeyCredentialCreationOptions
    {
        return PublicKeyCredentialCreationOptions::create(
            PublicKeyCredentialRpEntity::create($this->id, $this->id),
            PublicKeyCredentialUserEntity::create($account, $handle, $account),
            $challenge,
            array_map(PublicKeyCredentialParameters::createPk(...), self::ALGORITHMS),
            // The device keeps the passkey, so that it finds its user on the login page.
            AuthenticatorSelectionCriteria::create(
                userVerification: AuthenticatorSelectionCriteria::USER_VERIFICATION_REQUIREMENT_REQUIRED,
                residentKey: AuthenticatorSelectionCriteria::RESIDENT_KEY_REQUIREMENT_REQUIRED,
            ),
            PublicKeyCredentialCreationOptions::ATTESTATION_CONVEYANCE_PREFERENCE_NONE,
            $registered,
            self::CEREMONY_SECONDS * 1000,
        );
    }

    /** @param list<PublicKeyCredentialDescriptor> $allowed None at the login, which knows no user yet. */
    public function request(string $challenge, array $allowed): PublicKeyCredentialRequestOptions
    {
        return PublicKeyCredentialRequestOptions::create(
            $challenge,
            $this->id,
            $allowed,
            PublicKeyCredentialRequestOptions::USER_VERIFICATION_REQUIREMENT_REQUIRED,
            self::CEREMONY_SECONDS * 1000,
        );
    }

    /** @return array<mixed> What the browser passes to `navigator.credentials`. */
    public function toBrowser(PublicKeyCredentialCreationOptions|PublicKeyCredentialRequestOptions $options): array
    {
        return (array) $this->serializer->normalize($options, 'json', [AbstractObjectNormalizer::SKIP_NULL_VALUES => true]);
    }

    /** The browser's answer, or null when it is none. */
    public function read(string $credential): ?PublicKeyCredential
    {
        try {
            return $this->serializer->deserialize($credential, PublicKeyCredential::class, 'json');
        } catch (Throwable) {
            // The reader throws whatever a malformed answer makes of its types.
            return null;
        }
    }

    /** What the answer registers, or null when it doesn't answer the ceremony. */
    public function registered(PublicKeyCredential $credential, PublicKeyCredentialCreationOptions $options): ?CredentialRecord
    {
        if (! $credential->response instanceof AuthenticatorAttestationResponse) {
            return null;
        }
        try {
            return AuthenticatorAttestationResponseValidator::create($this->steps->creationCeremony())->check($credential->response, $options, $this->id);
        } catch (Throwable) {
            // A malformed key or signature fails in the libraries underneath, each with its own.
            return null;
        }
    }

    /**
     * The passkey as the answer used it, or null when it doesn't answer the ceremony. A counter that didn't grow is a copied
     * device's.
     *
     * @param  string|null  $handle  The user's, where the ceremony was theirs. Without one, the answer has to hold it.
     */
    public function asserted(PublicKeyCredential $credential, CredentialRecord $record, PublicKeyCredentialRequestOptions $options, ?string $handle): ?CredentialRecord
    {
        if (! $credential->response instanceof AuthenticatorAssertionResponse) {
            return null;
        }
        try {
            return AuthenticatorAssertionResponseValidator::create($this->steps->requestCeremony())->check($record, $credential->response, $options, $this->id, $handle);
        } catch (Throwable) {
            return null;
        }
    }

    /** @return array<mixed> */
    public function store(CredentialRecord $record): array
    {
        return (array) $this->serializer->normalize($record, 'json');
    }

    /** @param array<mixed> $stored */
    public function stored(array $stored): CredentialRecord
    {
        return $this->serializer->deserialize(json_encode($stored, JSON_THROW_ON_ERROR), CredentialRecord::class, 'json');
    }

    /** @return array{string, string} */
    private static function of(string $url): array
    {
        $scheme = strtolower((string) parse_url($url, PHP_URL_SCHEME));
        $host = strtolower((string) parse_url($url, PHP_URL_HOST));
        $port = parse_url($url, PHP_URL_PORT);
        $isLocal = $host === 'localhost' || str_ends_with($host, '.localhost');
        // Browsers offer WebAuthn to a secure context alone, and none to an address.
        if ($host === '' || str_starts_with($host, '[') || filter_var($host, FILTER_VALIDATE_IP) !== false || ! ($scheme === 'https' || $scheme === 'http' && $isLocal)) {
            throw new LogicException("passkeys() needs an `app.url` that is https with a domain, or http://localhost, and it is [{$url}]. Set APP_URL to such an address.");
        }

        return [$host, "{$scheme}://{$host}".(is_int($port) ? ":{$port}" : '')];
    }
}
