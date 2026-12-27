package oauth

import (
	"context"
	"encoding/json/jsontext"
	"errors"
	"fmt"
	"io"
	"net"
	"net/http"
	"net/netip"
	"net/url"
	"strconv"
	"strings"
	"time"

	"go.laravel.com/httpclient"
)

// The server fetches a client's metadata document from a URL that anyone may send it, so each fetch reaches a public
// address over HTTPS alone, follows no redirect, uses no proxy and reads a few kilobytes within seconds.

const (
	fetchTimeout = 5 * time.Second

	// Whatever the document's Cache-Control says.
	minFresh     = 5 * time.Minute
	maxFresh     = 24 * time.Hour
	defaultFresh = time.Hour
)

// The URL may not be fetched, or what it serves isn't what was asked: a later try fails alike.
type refusedFetch struct{ reason string }

func (e *refusedFetch) Error() string { return e.reason }

// The URL couldn't be reached, or its server failed, which a later try may get past.
type unavailableFetch struct {
	reason string
	// What the network said, for the log alone.
	cause error
}

func (e *unavailableFetch) Error() string {
	if e.cause == nil {
		return e.reason
	}

	return e.reason + ": " + e.cause.Error()
}

func (e *unavailableFetch) Unwrap() error { return e.cause }

type specialUseError struct{ host string }

func (e *specialUseError) Error() string { return e.host + " resolves to a special-use address" }

type fetched struct {
	body  jsontext.Value
	fresh time.Duration
}

var publicTransport = &http.Transport{
	DialContext:           dialPublic,
	ForceAttemptHTTP2:     true,
	TLSHandshakeTimeout:   fetchTimeout,
	ResponseHeaderTimeout: fetchTimeout,
	IdleConnTimeout:       time.Minute,
	MaxIdleConns:          10,
}

// Dials the address that it checked, so that a second lookup can't answer with another. A host with a public and a
// private address is refused whole.
func dialPublic(ctx context.Context, network, address string) (net.Conn, error) {
	host, port, err := net.SplitHostPort(address)
	if err != nil {
		return nil, err
	}
	addresses, err := net.DefaultResolver.LookupNetIP(ctx, "ip", host)
	if err != nil {
		return nil, err
	}
	if len(addresses) == 0 {
		return nil, &specialUseError{host}
	}
	for _, found := range addresses {
		if isSpecialUse(found) {
			return nil, &specialUseError{host}
		}
	}
	var failures []error
	for _, found := range addresses {
		conn, err := (&net.Dialer{Timeout: fetchTimeout}).DialContext(ctx, network, net.JoinHostPort(found.Unmap().String(), port))
		if err == nil {
			return conn, nil
		}
		failures = append(failures, err)
	}

	return nil, errors.Join(failures...)
}

func fetch(ctx context.Context, address string, limit int) (*fetched, error) {
	parsed, err := url.Parse(address)
	if err != nil {
		return nil, &refusedFetch{fmt.Sprintf("`%s` isn't a URL", address)}
	}
	if parsed.Scheme != "https" {
		return nil, &refusedFetch{fmt.Sprintf("`%s` isn't an HTTPS URL", address)}
	}
	if parsed.Hostname() == "" {
		return nil, &refusedFetch{fmt.Sprintf("`%s` has no host", address)}
	}
	if literal, err := netip.ParseAddr(parsed.Hostname()); err == nil && isSpecialUse(literal) {
		return nil, &refusedFetch{fmt.Sprintf("`%s` is a special-use address", address)}
	}
	limited, cancel := context.WithTimeout(ctx, fetchTimeout)
	defer cancel()
	response, err := httpclient.Transport(publicTransport).
		CheckRedirect(func(*http.Request, []*http.Request) error { return http.ErrUseLastResponse }).
		Timeout(fetchTimeout).
		AcceptJSON().
		Stream(limited, http.MethodGet, address)
	if err != nil {
		return nil, classify(ctx, address, err)
	}
	defer func() { _ = response.Body.Close() }()
	switch {
	case response.StatusCode >= 500:
		return nil, &unavailableFetch{reason: fmt.Sprintf("`%s` answered %d", address, response.StatusCode)}
	case response.StatusCode != http.StatusOK:
		return nil, &refusedFetch{fmt.Sprintf("`%s` answered %d, not 200", address, response.StatusCode)}
	}
	body, err := io.ReadAll(io.LimitReader(response.Body, int64(limit)+1))
	if err != nil {
		return nil, classify(ctx, address, err)
	}
	if len(body) > limit {
		return nil, &refusedFetch{fmt.Sprintf("`%s` served more than %d bytes", address, limit)}
	}
	// Refuses a name that an object repeats too, which two readers could take for two values.
	if !jsontext.Value(body).IsValid() {
		return nil, &refusedFetch{fmt.Sprintf("`%s` didn't serve JSON", address)}
	}

	return &fetched{body: body, fresh: freshFor(response.Header.Get("Cache-Control"))}, nil
}

func classify(ctx context.Context, address string, err error) error {
	if _, ok := errors.AsType[*specialUseError](err); ok {
		return &refusedFetch{fmt.Sprintf("`%s` resolves to a special-use address", address)}
	}
	// The request itself ended, and its fetch with it.
	if ctx.Err() != nil {
		return ctx.Err()
	}

	// What the network said stays out of an answer that anyone may ask for.
	return &unavailableFetch{fmt.Sprintf("`%s` couldn't be reached", address), err}
}

func freshFor(header string) time.Duration {
	fresh := defaultFresh
	for directive := range strings.SplitSeq(header, ",") {
		name, value, _ := strings.Cut(strings.TrimSpace(directive), "=")
		switch strings.ToLower(name) {
		case "no-store", "no-cache":
			return minFresh
		case "max-age":
			if seconds, err := strconv.ParseInt(strings.Trim(value, `"`), 10, 32); err == nil {
				fresh = min(max(time.Duration(seconds)*time.Second, minFresh), maxFresh)
			}
		}
	}

	return fresh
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
	for _, prefix := range specialUse {
		if prefix.Contains(address) {
			return true
		}
	}

	return false
}
