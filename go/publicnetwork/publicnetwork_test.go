package publicnetwork

import (
	"errors"
	"net/http"
	"net/http/httptest"
	"net/netip"
	"net/url"
	"testing"
)

func TestAnAddressThatAUserTypedIsChecked(t *testing.T) {
	for address, want := range map[string]error{
		"https://shop.example/hooks":      nil,
		"https://1.1.1.1:8443/hooks":      nil,
		"http://ERP.internal:8080/hooks":  nil,
		"http://10.0.0.5/hooks":           nil,
		"http://erp_api/hooks":            nil,
		"https://münchen.example/hooks":   nil,
		"https://shop.example./hooks":     nil,
		"shop.example":                    ErrNotURL,
		"https:///hooks":                  ErrNotURL,
		"http://shop.example/hooks":       ErrNotHTTPS,
		"ftp://erp.internal/hooks":        ErrNotHTTPS,
		"https://user@shop.example/hooks": ErrUserInfo,
		"https://10.0.0.6/hooks":          ErrNotPublic,
		"https://[::1]/hooks":             ErrNotPublic,
		"https://2130706433/hooks":        ErrNotPublic,
		"https://0x7f.1/hooks":            ErrNotPublic,
	} {
		if err := Check(address, "erp.internal", "10.0.0.5", "erp_api"); !errors.Is(err, want) || (want == nil) != (err == nil) {
			t.Errorf("%s is checked with %v, not %v", address, err, want)
		}
	}
}

func TestSpecialUseAddressesAreRefused(t *testing.T) {
	for _, special := range []string{
		"0.0.0.0", "10.1.2.3", "100.64.0.1", "127.0.0.1", "169.254.169.254", "172.16.0.1", "192.0.0.8", "192.0.2.1",
		"192.168.1.1", "198.18.0.1", "198.51.100.1", "203.0.113.1", "224.0.0.1", "240.0.0.1", "255.255.255.255",
		"::", "::1", "::127.0.0.1", "::ffff:127.0.0.1", "::ffff:10.0.0.1", "64:ff9b::a00:1", "100::1", "2001::1",
		"2001:db8::1", "2002:a00:1::1", "fc00::1", "fd12:3456::1", "fe80::1", "fe80::1%en0", "fec0::1", "ff02::1",
	} {
		if !isSpecialUse(netip.MustParseAddr(special)) {
			t.Errorf("%s passes for a public address", special)
		}
	}
	for _, public := range []string{"1.1.1.1", "8.8.8.8", "160.79.104.10", "2606:4700:4700::1111", "::ffff:1.1.1.1"} {
		if isSpecialUse(netip.MustParseAddr(public)) {
			t.Errorf("%s is refused", public)
		}
	}
}

func TestARequestReachesAPrivateHostOnlyWhenItIsAllowed(t *testing.T) {
	server := httptest.NewServer(http.RedirectHandler("/elsewhere", http.StatusFound))
	defer server.Close()
	parsed, err := url.Parse(server.URL)
	if err != nil {
		t.Fatal(err)
	}
	for _, host := range []string{"127.0.0.1", "localhost"} {
		address := "http://" + host + ":" + parsed.Port()
		client := &http.Client{Transport: Transport(), CheckRedirect: NoRedirect}
		if response, err := client.Get(address); !errors.Is(err, ErrNotPublic) {
			t.Errorf("%s answers %v, %v", address, response, err)
		}
		client.Transport = Transport(host)
		response, err := client.Get(address)
		if err != nil {
			t.Errorf("the allowed host %s answers %v", host, err)
			continue
		}
		if err := response.Body.Close(); err != nil || response.StatusCode != http.StatusFound {
			t.Errorf("the allowed host %s answers %d, %v, not its redirect", host, response.StatusCode, err)
		}
	}
}
