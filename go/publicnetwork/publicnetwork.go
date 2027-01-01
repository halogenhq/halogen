// Package publicnetwork calls an address that a user typed, such as a
// webhook's, at public addresses alone. A host that the application allows may
// be private and use http:
//
//	var transport = publicnetwork.Transport("erp.internal")
//
//	if err := publicnetwork.Check(url, "erp.internal"); err != nil {
//		return err
//	}
//	_, err := httpclient.Transport(transport).CheckRedirect(publicnetwork.NoRedirect).JSON(body).Post(ctx, url)
package publicnetwork

import (
	"context"
	"errors"
	"fmt"
	"net"
	"net/http"
	"net/netip"
	"net/url"
	"regexp"
	"slices"
	"strings"
	"time"
)

// Why an address is refused.
var (
	// ErrNotURL is an address that isn't a URL with a host.
	ErrNotURL = errors.New("the address isn't a URL with a host")
	// ErrNotHTTPS is a URL of another scheme than https.
	ErrNotHTTPS = errors.New("the address isn't an HTTPS URL")
	// ErrUserInfo is a URL that holds a user name or a password.
	ErrUserInfo = errors.New("the address holds a user name or a password")
	// ErrNotPublic is a host that is a private, local or reserved address,
	// resolves to one, or is written as a number.
	ErrNotPublic = errors.New("the address isn't a public one")
)

const dialTimeout = 10 * time.Second

var number = regexp.MustCompile(`(?i)(?:^|\.)(?:\d+|0x[0-9a-f]*)\.?$`)

// Check reports what is wrong with the address as a user typed it: ErrNotURL,
// ErrNotHTTPS, ErrNotPublic or ErrUserInfo. It looks up no host, which the
// Transport does as it connects.
func Check(address string, allowedHosts ...string) error {
	parsed, err := url.Parse(address)
	if err != nil || parsed.Hostname() == "" {
		return ErrNotURL
	}
	host := parsed.Hostname()
	allowed := isAllowed(host, allowedHosts)
	switch literal, err := netip.ParseAddr(host); {
	case parsed.Scheme != "https" && (parsed.Scheme != "http" || !allowed):
		return ErrNotHTTPS
	case !allowed && (err == nil && isSpecialUse(literal) || err != nil && number.MatchString(host)):
		return ErrNotPublic
	case parsed.User != nil:
		return ErrUserInfo
	}

	return nil
}

// Transport returns a transport that connects to public addresses alone, and
// to the address that it checked, without a proxy. A request to any other
// fails with ErrNotPublic. Keep it for your requests, since each has
// connections of its own. Pass [NoRedirect] to the client, which follows a
// redirect otherwise.
func Transport(allowedHosts ...string) *http.Transport {
	allowed := slices.Clone(allowedHosts)

	return &http.Transport{
		DialContext: func(ctx context.Context, network, address string) (net.Conn, error) {
			return dial(ctx, network, address, allowed)
		},
		ForceAttemptHTTP2:   true,
		TLSHandshakeTimeout: dialTimeout,
		IdleConnTimeout:     time.Minute,
		MaxIdleConns:        10,
	}
}

// NoRedirect has an HTTP client answer with a redirect in place of following
// it.
func NoRedirect(*http.Request, []*http.Request) error { return http.ErrUseLastResponse }

// Dials the address that it checked, so that a second lookup can't answer with another. A host with a public and a
// private address is refused whole.
func dial(ctx context.Context, network, address string, allowedHosts []string) (net.Conn, error) {
	host, port, err := net.SplitHostPort(address)
	if err != nil {
		return nil, err
	}
	dialer := &net.Dialer{Timeout: dialTimeout}
	if isAllowed(host, allowedHosts) {
		return dialer.DialContext(ctx, network, address)
	}
	addresses, err := net.DefaultResolver.LookupNetIP(ctx, "ip", host)
	if err != nil {
		return nil, err
	}
	if len(addresses) == 0 || slices.ContainsFunc(addresses, isSpecialUse) {
		return nil, fmt.Errorf("%s: %w", host, ErrNotPublic)
	}
	var failures []error
	for _, found := range addresses {
		conn, err := dialer.DialContext(ctx, network, net.JoinHostPort(found.Unmap().String(), port))
		if err == nil {
			return conn, nil
		}
		failures = append(failures, err)
	}

	return nil, errors.Join(failures...)
}

func isAllowed(host string, allowedHosts []string) bool {
	return slices.ContainsFunc(allowedHosts, func(allowed string) bool { return strings.EqualFold(allowed, host) })
}

// RFC 6890's, and the IPv6 ranges that embed an IPv4 address or translate to one.
var specialUse = func() []netip.Prefix {
	var prefixes []netip.Prefix
	for _, prefix := range []string{
		"0.0.0.0/8", "10.0.0.0/8", "100.64.0.0/10", "127.0.0.0/8", "169.254.0.0/16", "172.16.0.0/12",
		"192.0.0.0/24", "192.0.2.0/24", "192.88.99.0/24", "192.168.0.0/16", "198.18.0.0/15",
		"198.51.100.0/24", "203.0.113.0/24", "224.0.0.0/4", "240.0.0.0/4",
		"::/96", "64:ff9b::/32", "100::/64", "2001::/23", "2001:db8::/32", "2002::/16",
		"fc00::/7", "fe80::/10", "fec0::/10", "ff00::/8",
	} {
		prefixes = append(prefixes, netip.MustParsePrefix(prefix))
	}

	return prefixes
}()

func isSpecialUse(address netip.Addr) bool {
	address = address.Unmap().WithZone("")

	return slices.ContainsFunc(specialUse, func(prefix netip.Prefix) bool { return prefix.Contains(address) })
}
