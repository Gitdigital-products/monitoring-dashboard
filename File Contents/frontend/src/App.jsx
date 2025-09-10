import { useEffect, useState } from "react";
import axios from "axios";

function App() {
  const [health, setHealth] = useState(null);

  useEffect(() => {
    axios.get("http://localhost:4300/health").then((res) => {
      setHealth(res.data);
    });
  }, []);

  return (
    <div style={{ fontFamily: "sans-serif", padding: "20px" }}>
      <h1>📊 Monitoring Dashboard</h1>
      {health ? (
        <pre>{JSON.stringify(health, null, 2)}</pre>
      ) : (
        <p>Loading health data...</p>
      )}
    </div>
  );
}

export default App;
