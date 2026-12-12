import numpy as np, hnswlib, time
class Lcg:
    def __init__(s,x): s.s=x
    def next(s):
        s.s=(s.s*6364136223846793005+1442695040888963407)&(2**64-1)
        return np.float32(np.float32((s.s>>40)/float(1<<24))*np.float32(2)-np.float32(1))
def vec(r,d): return np.array([r.next() for _ in range(d)],dtype=np.float32)
def run(n,dim=128):
    r=Lcg(42); [vec(r,dim) for _ in range(50)]
    X=np.stack([vec(r,dim) for _ in range(n)])
    q=Lcg(7); Q=np.stack([vec(q,dim) for _ in range(100)])
    Xn=X/np.linalg.norm(X,axis=1,keepdims=True); Qn=Q/np.linalg.norm(Q,axis=1,keepdims=True)
    truth=np.argsort(-(Qn@Xn.T),axis=1,kind='stable')[:,:10]
    idx=hnswlib.Index(space='cosine',dim=dim); idx.init_index(max_elements=n,M=16,ef_construction=200,random_seed=1)
    idx.set_num_threads(1); t=time.time(); idx.add_items(X); tb=time.time()-t
    for ef in [10,64,128,200,400,800]:
        idx.set_ef(ef); l,_=idx.knn_query(Q,k=10)
        rec=sum(len(set(a)&set(b)) for a,b in zip(l,truth))/1000
        print(f"hnswlib n={n} d={dim} ef={ef} recall@10={rec:.3f} build={tb:.1f}s",flush=True)
run(22000); run(30000)
