#include <bits/stdc++.h>
using namespace std;
/*-------------------------------------------------------------------------------------------*/
#define ll long long
#define endl "\n"
#define fo for (int i = 0; i < n; i++)
#define pb push_back
#define vll vector<ll>
#define vi vector<int>
#define pll pair<ll, ll>
#define all(x) (x).begin(), (x).end()
#define fast_io                                                                \
  ios_base::sync_with_stdio(false);                                            \
  cin.tie(NULL);
#ifndef ONLINE_JUDGE
#define debugMode()                                                            \
  freopen("input.txt", "r", stdin);                                            \
  freopen("output.txt", "w", stdout);
#else
#define debugMode()
#endif

/*-------------------------------------------------------------------------------------------*/

void solve() {
  ll n, c;
  cin >> n >> c;
  vll a(n), b(n);
  for (auto &x : a)
    cin >> x;
  for (auto &x : b)
    cin >> x;
  // inputs
  ll cases = 0;
  ll case1 = 0;
  ll case2 = 0;
  for (int i = 0; i < n; i++) {
    ll temp = a[i] - b[i];
    if (temp != abs(temp)) {
      cases = 2;
      break;
    } else {
      case1 += temp;
      cases = 1;
    }
  }
  sort(all(a));
  sort(all(b));
  bool ans = false;
  for (int i = 0; i < n; i++) {
    ll temp = a[i] - b[i];
    case2 += temp;
    if (abs(temp) != temp) {
      ans = true;
      break;
    }
  }

  if (ans == true)
    cout << -1 << endl;
  else {
    if (cases == 1) {
      cout << case1 << endl;
    } else {
      cout << case2+c << endl;
    }
  }
}

int main() {
  debugMode();
  fast_io;
  int t = 1;
  cin >> t;
  while (t--) {
    solve();
  }
  return 0;
}
