# SPDX-License-Identifier: MIT

from pathlib import Path
import unittest


SOURCE = Path(__file__).resolve().parents[1] / "v2" / "services" / "market_stream.rb"


class MarketStreamRedisPubsubTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = SOURCE.read_text()

    def test_market_stream_declares_required_redis_channels(self):
        self.assertIn("market:trades", self.source)
        self.assertIn("market:orders", self.source)
        self.assertIn("market:ticker", self.source)
        self.assertIn("subscribe(*Constants::REDIS_CHANNELS.values)", self.source)

    def test_market_stream_uses_bounded_backoff_formula_for_reconnects(self):
        self.assertIn("2 ** (attempt + 2)", self.source)
        self.assertIn("Constants::WS_RECONNECT_MIN", self.source)
        self.assertIn("Constants::WS_RECONNECT_MAX", self.source)
        self.assertIn("Constants::REDIS_RECONNECT_MIN", self.source)
        self.assertIn("Constants::REDIS_RECONNECT_MAX", self.source)

    def test_market_stream_exposes_redis_health_contract(self):
        self.assertIn("get '/health/redis'", self.source)
        self.assertIn("connected: false", self.source)
        self.assertIn("last_ping_ms: 0", self.source)


if __name__ == "__main__":
    unittest.main()
